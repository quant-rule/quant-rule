# Image Registry, SBOM, and CVE Contract

- Date: 2026-11-24 (UTC)
- Status: Current for v1.9.3; the image is unsigned by design under
  [ADR-PC-001](../../adr/2026-11-29/1230-programme-boundary.md)
- Issue: [#1120](https://github.com/quant-rule/quant-rule/issues/1120), [#1121](https://github.com/quant-rule/quant-rule/issues/1121)
- Claim type: Behaviour Claim
- Related: [ADR-1120](../../adr/2026-11-24/1120-image-distribution.md), [reference topologies](reference-topologies.md), [release workflow](../../workflows/release-operations.md), [releases](../../releases/README.md), [deploy/v3](../2026-11-22/deploy-v3.md), [HA deployment](../../manual/15-ha-deployment.md)

The release unit is one application image addressed by a registry reference and
a `sha256:` manifest digest. The image is pulled from a public package and
described by an SPDX SBOM and a CVE scan. It is **not** signed. This contract
defines the reference, the evidence, the deployment gate, and the boundary.

## 1. Reference and digest

| Item | Value |
|---|---|
| Registry | `ghcr.io` |
| Package | `ghcr.io/quant-rule/quantrule-platform` (public) |
| Primary pull | `ghcr.io/quant-rule/quantrule-platform@sha256:<64 lowercase hex>` |
| Version image tag | `ghcr.io/quant-rule/quantrule-platform:vX.Y.Z` |
| Build tag | `ghcr.io/quant-rule/quantrule-platform:sha-<commit>` |
| Staging tag | `ghcr.io/quant-rule/quantrule-platform:staging-<commit>` |
| Descriptor field | `image.reference` plus `image.digest`; render emits `reference@digest` |
| Platform | `linux/amd64`, built once from `Dockerfile.release` |

The digest is the manifest digest returned by
`docker buildx imagetools inspect`. A tag is a convenience name; a deployment
uses `reference@digest`. A host pulls anonymously because the package is public.
A private package is an operator override and needs a host registry credential;
it is not the default.

The sample and lab descriptors use the fixture digest
`sha256:cdace4a996c06cd6142fb63eb23a52136c071d9450fe0e07f5556fc26b9edabe`.
That digest is a labelled example, not a published image. `qr-deploy check
--release` and `QR_DEPLOY_RELEASE=1` reject it; the default sample/lab check stays
green. An operator writes a production descriptor with
`tools/release.sh pin`.

The 16 infrastructure image pins (`images.*`) are separate from the app pin.
Thirteen deployable pins and the Patroni base are resolved from registry
metadata; `minio`, `minio_client`, the app, and the derived Patroni pgBackRest
image remain fixture templates. The v3 reference descriptors are therefore
lab/reference templates, not a supported production deployment.

## 2. GHCR package and permissions

The release workflow logs in with `GITHUB_TOKEN` under the image job's
`packages: write` permission. The release job keeps `contents: write` and
`actions: read`; it does not sign. A package is public by operator choice in the
GitHub package settings; the workflow cannot make it public.

A host needs only network access to `ghcr.io`. No pull secret, Docker config, or
registry account is required. A deployment host that cannot reach GHCR uses the
offline path in section 3.

## 3. Offline OCI bundle

`tools/release.sh bundle <reference@digest> <out-dir>` uses skopeo to write an
OCI layout, hashes every bundled file in `bundle.json`, starts no daemon, and
deletes nothing. There is no signature evidence directory and no `signed-image`
proof. The bundle is transport, not a second trust root.

On the offline host:

```bash
docker run -d --rm -p 127.0.0.1:5000:5000 \
  registry:2@sha256:a3d8aaa63ed8681a604f1dea0aa03f100d5895b6a58ace528858a7b332415373
skopeo copy oci:bundle:latest docker://127.0.0.1:5000/quantrule-platform@sha256:<digest>
# or copy directly into the host store:
skopeo copy oci:bundle:latest docker-daemon:quantrule-platform@sha256:<digest>
```

The local registry is transient and loopback-only. It is not an HA registry, is
not backed up, and is not a deployment dependency.

## 4. Unsigned boundary

The image has no cosign signature, attestation bundle, public key, or signed-image
proof. The trust boundary is:

- the public GHCR package and its account controls;
- the immutable `reference@digest` in the descriptor;
- the SPDX SBOM and CVE report generated from that digest;
- the release note and the tag workflow record.

Residual risk: a compromised registry account or package could serve different
content for the same tag or digest. Digest pinning narrows the window but does
not eliminate it. The human accepted this boundary on 2026-11-29 in ADR-PC-001.
No signing key is generated, stored, or required, and no agent may claim a
signature.

## 5. SBOM, CVE, and release gate

The release workflow generates an SPDX SBOM from the exact image digest, runs
Grype plus `cargo audit`, and gates on the expiring
`deploy/release/cve-allowlist.json`. The SBOM and CVE report are release assets.
The release body records the image digest, SBOM hash, CVE summary, and
`Image signature: none (ADR-PC-001)`.

A release at or after v1.6.3 must carry that signature line. A `pending`
signature is a defect. Historical notes before v1.6.3 keep their recorded state.

## 6. Deployment gate

`qr-deploy validate --release` rejects the fixture app digest, the fixture
`minio`/`minio_client`/`patroni` digests, and the retired infrastructure
fixtures. `tools/swarm.sh bootstrap` and `upgrade` require a
`reference@sha256:<digest>` and a release-valid descriptor; they do not call a
signature verifier and do not require `--allow-unverified` for a release
descriptor. The lab uses its fixture pins explicitly.

`qr-deploy check --remote docker` compares every running task's image with the
descriptor image, ignoring a stopped task and failing a foreign or missing
running image. `--runtime` runs the descriptor image's health probe and requires
all seven services to report the descriptor digest.

## 7. Boundary

- No signed image, cosign key, attestation bundle, or `signed-image/` proof.
- No production v3 descriptor: the reference descriptors are lab/reference
  templates with fixture pins.
- No private registry, HA registry, or second site.
- The release unit remains the digest; a tag is never moved or reused.

## 8. Verification

| Check | Evidence |
|---|---|
| One image digest | `docker buildx imagetools inspect`; release workflow |
| SBOM/CVE | `sbom-<tag>.spdx.json`, `cve-report-<tag>.json` release assets |
| No signature | `Image signature: none (ADR-PC-001)`; no cosign key in the tree |
| Fixture refusal | `qr-deploy validate --release` on a fixture descriptor |
| Deploy digest | `qr-deploy check --remote docker`; `--runtime` 7/7 |
