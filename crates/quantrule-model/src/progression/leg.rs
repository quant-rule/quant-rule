//! The per-scale progression leg and its lifecycle.
//!
//! A leg is created from a pivot candidate, promoted when the candidate
//! confirms, and ended by completion, supersession, or invalidation. The leg
//! owns its target, its target version and stability, and its measured
//! progress. The module is pure: it reads the candidate, the confirmed-level
//! registry, and the close passed to it.

use crate::input::ProgressionSettings;
use crate::kernel::UnavailableReason;
use crate::readings::{PivotCandidate, PivotKind};

use super::ProgressionLeg;
use super::target::{self, Target};

/// Contract §8.4 lifecycle codes.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lifecycle {
    /// 0: the origin is not yet confirmed.
    Forming = 0,
    /// 1: the origin is confirmed and the leg is live.
    Active = 1,
    /// 2: an opposing pivot of the same scale confirmed.
    Completed = 2,
    /// 3: price closed beyond the origin against the leg.
    Invalidated = 3,
    /// 4: a newer pivot of the same kind replaced the leg.
    Superseded = 4,
}

impl Lifecycle {
    /// Returns the contract's code.
    pub(crate) const fn code(self) -> u8 {
        self as u8
    }

    /// Whether the lifecycle is final.
    pub(crate) const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Invalidated | Self::Superseded)
    }
}

/// One leg's mutable state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Leg {
    /// The per-series creation-order identifier.
    pub(crate) id: u64,
    /// The pivot scale.
    pub(crate) scale: crate::readings::PivotScale,
    /// +1 for an upward leg, -1 for a downward leg.
    pub(crate) direction: i8,
    /// The candidate high or low.
    pub(crate) origin_price: f64,
    /// The bar the pivot occurred on.
    pub(crate) origin_occurred_at: usize,
    /// The confirmation bar, once confirmed.
    pub(crate) origin_available_at: Option<usize>,
    /// Whether the origin pivot is confirmed.
    pub(crate) origin_confirmed: bool,
    /// A usable ATR 14 at the origin bar, if one exists.
    pub(crate) atr_at_origin: Option<f64>,
    /// The target stability window in bars.
    pub(crate) stability_bars: usize,
    /// The invalidation distance in ATR units.
    pub(crate) invalidation_atr: f64,
    /// The minimum usable target distance in ATR units.
    pub(crate) min_target_atr: f64,
    /// The selected target, if one exists.
    pub(crate) target: Option<Target>,
    /// The number of target revisions.
    pub(crate) target_version: u32,
    /// Whether the target is stable.
    pub(crate) target_stable: bool,
    /// The bar of the most recent target revision, until it stabilises.
    revision_bar: Option<usize>,
    /// The lifecycle code.
    pub(crate) lifecycle: Lifecycle,
    /// `(Close - origin) / (target - origin)`, unclamped.
    pub(crate) progress: Option<f64>,
    /// `Close - origin`.
    pub(crate) displacement_price: Option<f64>,
    /// `(Close - origin) / ATR_at_origin`.
    pub(crate) displacement_atr: Option<f64>,
    /// The ordinal stage, 0..5 or null.
    pub(crate) stage: Option<i8>,
    /// Whether the most recent bar had no candle. A null progress then means
    /// the close was missing, not that the target degenerated.
    missing_close: bool,
    /// 1 when progress reached 1, 0 below it, null without progress.
    pub(crate) target_reached: Option<u8>,
    /// A forming leg's recorded close beyond its origin against it.
    pub(crate) breached: bool,
    /// Whether the terminal measurements are frozen.
    frozen: bool,
}

impl Leg {
    /// Creates a forming leg from a pivot candidate.
    ///
    /// The target is selected from the levels knowable at the candidate's own
    /// bar. The leg never reads a level that is not yet available.
    #[cfg(test)]
    pub(crate) fn new(
        id: u64,
        candidate: PivotCandidate,
        index: &target::LevelIndex,
        atr_at_origin: Option<f64>,
    ) -> Self {
        Self::new_with_settings(
            id,
            candidate,
            index,
            atr_at_origin,
            ProgressionSettings::DEFAULT,
        )
    }

    /// Creates a forming leg with explicit progression settings.
    pub(crate) fn new_with_settings(
        id: u64,
        candidate: PivotCandidate,
        index: &target::LevelIndex,
        atr_at_origin: Option<f64>,
        settings: ProgressionSettings,
    ) -> Self {
        let direction = match candidate.kind {
            PivotKind::Low => 1,
            PivotKind::High => -1,
        };
        let target = target::select_index_with_settings(
            index,
            candidate.scale,
            direction,
            candidate.price,
            atr_at_origin,
            settings.target_atr,
        );

        Self {
            id,
            scale: candidate.scale,
            direction,
            origin_price: candidate.price,
            origin_occurred_at: candidate.occurred_at,
            origin_available_at: None,
            origin_confirmed: false,
            atr_at_origin,
            stability_bars: settings.stability_bars,
            invalidation_atr: settings.invalidation_atr,
            min_target_atr: settings.min_target_atr,
            target,
            target_version: 0,
            target_stable: target.is_some(),
            revision_bar: None,
            lifecycle: Lifecycle::Forming,
            progress: None,
            displacement_price: None,
            displacement_atr: None,
            stage: None,
            missing_close: false,
            target_reached: None,
            breached: false,
            frozen: false,
        }
    }

    /// Confirms the origin at `bar`.
    ///
    /// A forming leg becomes active. A leg that is already terminal keeps its
    /// terminal lifecycle, because a terminal state is final, but it still
    /// records that its origin confirmed.
    pub(crate) fn confirm(&mut self, bar: usize) {
        self.origin_confirmed = true;
        self.origin_available_at = Some(bar);
        // A confirmed origin is no longer forming, so a breach recorded while
        // it was forming is spent: the active rule applies from this bar on.
        self.breached = false;
        if self.lifecycle == Lifecycle::Forming {
            self.lifecycle = Lifecycle::Active;
        }
    }

    /// Moves the leg to a terminal lifecycle.
    ///
    /// The measurements are computed for the current bar by [`Self::update`],
    /// which then freezes them.
    pub(crate) fn terminate(&mut self, lifecycle: Lifecycle) {
        if !lifecycle.is_terminal() {
            return;
        }
        self.lifecycle = lifecycle;
        self.breached = false;
    }

    /// Applies a newly selected target.
    ///
    /// The version and stability change only when the selected price or basis
    /// actually changes, so a confirmation that leaves the nearest target in
    /// place does not manufacture a revision.
    pub(crate) fn revise(&mut self, target: Target, bar: usize) {
        let changed = match self.target {
            Some(current) => {
                current.price != target.price || current.basis_code != target.basis_code
            }
            None => true,
        };
        if !changed {
            return;
        }

        self.target = Some(target);
        self.target_version = self.target_version.saturating_add(1);
        self.target_stable = false;
        self.revision_bar = Some(bar);
    }

    /// Whether `close` is beyond the origin against the leg by more than
    /// `0.2 * ATR_at_origin`.
    ///
    /// A leg without a finite ATR can never be invalidated on this rule. A
    /// measured zero is finite, so any move beyond the origin invalidates it.
    pub(crate) fn breach(&self, close: f64) -> bool {
        let Some(atr) = self.atr_at_origin else {
            return false;
        };
        let beyond = if self.direction > 0 {
            self.origin_price - close
        } else {
            close - self.origin_price
        };
        beyond > self.invalidation_atr * atr
    }

    /// Observes one closed bar.
    ///
    /// The target's stability clock keeps advancing after the measurements
    /// freeze, because stability is a property of the unchanged reference, not
    /// of the frozen measurements. A terminal leg revised shortly before it
    /// ended must still become stable after three unchanged closed bars.
    /// A frozen terminal leg's progress, displacement, target, stage, and
    /// target-reached fields are not changed. A missing candle clears the
    /// measurements but still advances the target's stability clock, because
    /// the bar itself is closed.
    pub(crate) fn update(&mut self, close: Option<f64>, bar: usize) {
        self.update_stability(bar);

        if self.frozen {
            if self.lifecycle.is_terminal() {
                self.update_stage();
            }
            return;
        }

        match close {
            Some(close) => {
                self.missing_close = false;
                self.measure(close);
            }
            None => {
                self.missing_close = true;
                self.progress = None;
                self.displacement_price = None;
                self.displacement_atr = None;
                self.target_reached = None;
            }
        }
        self.update_stage();

        if self.lifecycle.is_terminal() {
            self.frozen = true;
        }
    }

    /// Why the leg's progress is null, or `None` when it is available.
    ///
    /// A forming leg reports the unconfirmed origin before the target state,
    /// because the origin is what the leg is still waiting for. A terminal or
    /// active leg reports the target state: no target, a degenerate target, a
    /// missing close, or a non-finite computation. The missing-close case can
    /// outlive the missing bar on a frozen terminal leg, which is why it is
    /// recorded rather than inferred.
    pub(crate) fn unavailable_reason(&self) -> Option<UnavailableReason> {
        if self.progress.is_some() {
            return None;
        }
        if self.lifecycle == Lifecycle::Forming {
            return Some(UnavailableReason::OriginUnconfirmed);
        }
        match self.target {
            None => Some(UnavailableReason::NoTarget),
            Some(_) if self.target_is_degenerate() => Some(UnavailableReason::InvalidDenominator),
            Some(_) if self.missing_close => Some(UnavailableReason::InsufficientBars),
            // A usable target and a close still leave a non-finite progress
            // only when the arithmetic overflows, which is a denominator the
            // caller cannot use.
            Some(_) => Some(UnavailableReason::InvalidDenominator),
        }
    }

    /// Builds the published record.
    pub(crate) fn record(&self, timeframe_secs: Option<u64>) -> ProgressionLeg {
        ProgressionLeg {
            leg_id: self.id,
            timeframe_secs,
            scale_code: self.scale.code(),
            origin_price: self.origin_price,
            origin_occurred_at: self.origin_occurred_at,
            origin_available_at: self.origin_available_at,
            origin_confirmed_code: u8::from(self.origin_confirmed),
            direction_code: self.direction,
            target_price: self.target.map(|target| target.price),
            target_basis_code: self.target.map(|target| target.basis_code),
            target_version: self.target_version,
            target_stable_code: u8::from(self.target_stable),
            progress: self.progress,
            displacement_price: self.displacement_price,
            displacement_atr: self.displacement_atr,
            lifecycle_code: self.lifecycle.code(),
            stage_code: self.stage,
            target_reached_code: self.target_reached,
        }
    }

    fn update_stability(&mut self, bar: usize) {
        if let Some(revision_bar) = self.revision_bar {
            if bar >= revision_bar.saturating_add(self.stability_bars) {
                self.target_stable = true;
                self.revision_bar = None;
            }
        } else {
            self.target_stable = self.target.is_some();
        }
    }

    fn measure(&mut self, close: f64) {
        self.displacement_price = Some(close - self.origin_price);
        self.displacement_atr = self
            .atr_at_origin
            .filter(|atr| *atr > 0.0)
            .map(|atr| (close - self.origin_price) / atr)
            .filter(|value| value.is_finite());

        let Some(target) = self.target else {
            self.progress = None;
            self.target_reached = None;
            return;
        };

        if self.target_is_degenerate() {
            self.progress = None;
            self.target_reached = None;
            return;
        }

        let progress = (close - self.origin_price) / (target.price - self.origin_price);
        if !progress.is_finite() {
            self.progress = None;
            self.target_reached = None;
            return;
        }

        self.progress = Some(progress);
        self.target_reached = Some(if progress >= 1.0 { 1 } else { 0 });
    }

    /// Whether the target is at the origin or closer than `0.2 * ATR_at_origin`.
    fn target_is_degenerate(&self) -> bool {
        let Some(target) = self.target else {
            return false;
        };
        let distance = (target.price - self.origin_price).abs();
        target.price == self.origin_price
            || self
                .atr_at_origin
                .is_some_and(|atr| distance < self.min_target_atr * atr)
    }

    fn update_stage(&mut self) {
        if self.lifecycle.is_terminal() {
            self.stage = (self.origin_confirmed && self.target_stable).then_some(5);
            return;
        }
        if self.lifecycle == Lifecycle::Forming || !self.target_stable {
            self.stage = None;
            return;
        }
        let Some(progress) = self.progress else {
            self.stage = None;
            return;
        };
        self.stage = Some(stage_for(progress));
    }
}

/// The contract's progress bucket: 0 below zero, then 0.25-wide bands, and 4
/// from 0.75 upward.
fn stage_for(progress: f64) -> i8 {
    if progress < 0.0 {
        0
    } else if progress < 0.25 {
        1
    } else if progress < 0.5 {
        2
    } else if progress < 0.75 {
        3
    } else {
        4
    }
}

#[cfg(test)]
mod tests;
