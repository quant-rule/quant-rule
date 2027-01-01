# The QuantRule operator interface: one command starts the stack.
#
# `make up` is the Linux path. Windows runs compose.yaml directly with the
# four PowerShell steps printed by `make help`; make is optional there. macOS is
# unsupported. Fedora may use Podman through `make up COMPOSE="podman compose"`.
#
# This file forwards to Docker Compose and the repository scripts only. It holds
# no domain logic, and it is not part of the product runtime.

.DEFAULT_GOAL := help
SHELL := /bin/sh

COMPOSE ?= docker compose
QR_URL ?= http://localhost:8080
CONFIG ?= config/examples/verify-mini/run.json
REPLICA ?= config/examples/verify-mini-replica/run.json
SECRETS_DIR ?= secrets
PKI_DIR ?= pki
ALLOW_WORKTREE_STACK ?= 0
COMPOSE_ENV = QR_SECRETS_DIR="$(abspath $(SECRETS_DIR))" QR_PKI_DIR="$(abspath $(PKI_DIR))" $(COMPOSE) --env-file "$(abspath $(SECRETS_DIR))/compose.env"
ACCOUNTS_PORT ?= 8081
ACCOUNTS_COMPOSE = QR_ACCOUNTS_PORT="$(ACCOUNTS_PORT)" QR_SECRETS_DIR="$(abspath $(SECRETS_DIR))" QR_PKI_DIR="$(abspath $(PKI_DIR))" $(COMPOSE) -p quantrule-accounts --env-file "$(abspath $(SECRETS_DIR))/compose.env" -f compose.yaml -f compose.accounts.yaml

.PHONY: help stack-check secrets pki up down reset logs ps scale gate verify test test-fast test-composed test-parity test-ha remote token compose-check backup restore dev-web accounts accounts-seed accounts-smoke accounts-down accounts-reset test-auth accounts-e2e swarm-validate swarm-render swarm-bootstrap swarm-status swarm-upgrade swarm-rollback swarm-verify stateful observability observability-preview release-preview release-pin release-verify

help: ## Show this help
	@awk 'BEGIN {FS = ":.*## "; printf "QuantRule make targets\n\n"} /^[a-zA-Z0-9_-]+:.*## / {printf "  %-15s %s\n", $$1, $$2}' $(MAKEFILE_LIST)
	@printf '\nWindows (PowerShell; make is optional): run wsl bash -c "tools/secrets.sh && tools/pki.sh", then:\n'
	@printf '  docker compose --env-file secrets/compose.env build\n'
	@printf '  docker compose --env-file secrets/compose.env create gateway\n'
	@printf '  $$env:QR_IMAGE_DIGEST = (docker compose --env-file secrets/compose.env images -q gateway | Select-Object -First 1)\n'
	@printf '  docker compose --env-file secrets/compose.env up -d --wait\n'
	@printf 'A direct Compose start must set QR_IMAGE_DIGEST; without it a server refuses run and stage submissions.\n'
	@printf 'Fedora: make up COMPOSE="podman compose".\n'

stack-check: ## Refuse to start the singleton stack from a linked worktree
	@if [ -f .git ] && [ "$(ALLOW_WORKTREE_STACK)" != "1" ]; then \
		echo "stack-check: this checkout is a linked worktree." >&2; \
		echo "stack-check: the QuantRule stack is a host singleton; run it from the main checkout," >&2; \
		echo "stack-check: or set ALLOW_WORKTREE_STACK=1 for an explicit branch-stack test." >&2; \
		echo "stack-check: stop a branch stack with 'make down' before removing the worktree." >&2; \
		exit 2; \
	fi

secrets: ## Create the local secret files (idempotent; FORCE=1 rotates)
	@./tools/secrets.sh --out "$(abspath $(SECRETS_DIR))" $(if $(FORCE),--force,)

pki: ## Create the local internal PKI (idempotent; FORCE=1 regenerates)
	@QR_PKI_DIR="$(abspath $(PKI_DIR))" ./tools/pki.sh --out "$(abspath $(PKI_DIR))" $(if $(FORCE),--force,)

up: stack-check secrets pki ## Build and start the default stack, wait for health, print the URL
	@command -v curl >/dev/null || { echo "up: curl is required to check /health" >&2; exit 1; }
	$(COMPOSE_ENV) build
	$(COMPOSE_ENV) create gateway
	@digest="$$($(COMPOSE_ENV) images -q gateway | head -n1)"; \
	if [ -z "$$digest" ]; then \
		echo "up: the built gateway image has no id; cannot record the run identity" >&2; \
		exit 1; \
	fi; \
	QR_IMAGE_DIGEST="$$digest" $(COMPOSE_ENV) up -d --wait
	@curl -fsS "$(QR_URL)/health" >/dev/null
	@version="$$(curl -fsS "$(QR_URL)/version" | sed -n 's/.*"product":"\([^"]*\)".*/\1/p')"; \
	if [ -z "$$version" ]; then \
		echo "up: the gateway did not report a product version" >&2; \
		exit 1; \
	fi; \
	printf 'QuantRule v%s ready → %s\n' "$$version" "$(QR_URL)"

accounts: stack-check secrets pki ## Start the disposable email-accounts stack and Mailpit
	@command -v curl >/dev/null || { echo "accounts: curl is required to check /health" >&2; exit 1; }
	@$(ACCOUNTS_COMPOSE) build
	@$(ACCOUNTS_COMPOSE) create gateway
	@digest="$$($(ACCOUNTS_COMPOSE) images -q gateway | head -n1)"; \
	if [ -z "$$digest" ]; then echo "accounts: the gateway image has no id" >&2; exit 1; fi; \
	QR_IMAGE_DIGEST="$$digest" $(ACCOUNTS_COMPOSE) up -d --wait
	@curl -fsS "http://localhost:$(ACCOUNTS_PORT)/health" >/dev/null
	@printf 'QuantRule accounts stack ready\n  gateway  http://localhost:%s\n  mailpit  http://localhost:8025\n  next     make accounts-seed\n' "$(ACCOUNTS_PORT)"

accounts-seed: ## Create test users, profiles, datasets, and sessions
	@QUANTRULE_API_URL="http://localhost:$(ACCOUNTS_PORT)/api/v1" ./tools/accounts/seed.sh

accounts-smoke: ## Prove isolation, legacy claim, and agent tokens
	@QUANTRULE_API_URL="http://localhost:$(ACCOUNTS_PORT)/api/v1" ./tools/accounts/smoke.sh

accounts-down: ## Stop the disposable accounts stack, keep its volumes
	@$(ACCOUNTS_COMPOSE) down

accounts-reset: ## Stop the disposable accounts stack and delete its volumes, after confirmation
	@printf 'This deletes the disposable accounts stack volumes. Continue? [y/N] '; \
	read -r answer || answer=""; \
	case "$$answer" in [yY]|[yY][eE][sS]) $(ACCOUNTS_COMPOSE) down -v ;; *) echo "accounts-reset: cancelled"; exit 1 ;; esac

test-auth: ## Run the fast auth unit and integration tests
	@cargo test -p quantrule-gateway auth
	@cargo test -p quantrule-shell auth_store

accounts-e2e: ## Run the fixture and real-browser accounts e2e against the accounts stack
	@command -v bun >/dev/null || { echo "accounts-e2e: Bun is required" >&2; exit 1; }
	@cd apps/web && bun run test:e2e:accounts
	@cd apps/web && QR_E2E_ACCOUNTS=1 QR_ACCOUNTS_PORT="$(ACCOUNTS_PORT)" bunx playwright test --project=chromium e2e/accounts-live.e2e.ts

compose-check: ## Run shell self-tests and validate base, remote, and accounts Compose files
	COMPOSE="$(COMPOSE)" ./tools/tooling-checks.sh

down: ## Stop the stack, keep volumes
	$(COMPOSE_ENV) down

reset: ## Stop and delete all volumes, after confirmation
	@printf 'This deletes every QuantRule volume. Continue? [y/N] '; \
	read -r answer || answer=""; \
	case "$$answer" in [yY]|[yY][eE][sS]) $(COMPOSE_ENV) down -v ;; *) echo "reset: cancelled"; exit 1 ;; esac

logs: ## Follow the stack logs
	$(COMPOSE_ENV) logs -f --tail=200

ps: ## Show container status
	$(COMPOSE_ENV) ps

scale: ## Scale model and backtest (make scale N=4)
	@case "$(N)" in \
		''|0|*[!0-9]*) echo "scale: set N to a whole number of at least 1, for example make scale N=4" >&2; exit 2 ;; \
	esac
	@active="$$($(COMPOSE_ENV) config --services)" || { echo "scale: cannot read the Compose service list" >&2; exit 1; }; \
	if printf '%s\n' "$$active" | grep -qx model; then \
		$(COMPOSE_ENV) up -d --no-deps --scale model=$(N) --scale backtest=$(N) model backtest; \
	else \
		echo "scale: model/backtest are not in the active Compose services; nothing was scaled." >&2; \
		echo "scale: this target scales model and backtest to N when those services are active." >&2; \
		exit 1; \
	fi

gate: ## Run the full workspace gate
	./tools/gate.sh

verify: ## Run two equivalent submissions and print the digest
	./tools/verify.sh --config $(CONFIG) --replica $(REPLICA) $(if $(EXPECTED),--expected '$(EXPECTED)')

test: test-fast ## Run the fast unit and integration tier
test-fast: ## Run the fast unit and integration tier
	./tools/test_tiers.sh fast
test-composed: ## Run the composed tier against the real stack
	./tools/test_tiers.sh composed
test-parity: ## Run the port-parity tier
	./tools/test_tiers.sh parity
test-ha: ## Run the opt-in Swarm HA lab (pass ARGS=--preview or ARGS=--confirm)
	./tools/test_tiers.sh ha $(ARGS)

stateful: ## Operate the v3 stateful tier (ARGS="--preview" or network/copy/start/wait/status)
	./tools/stateful.sh $(ARGS)
observability: ## Operate the v3 observability tier (ARGS="--preview" or copy/start/wait/status/verify)
	./tools/observability.sh $(ARGS)
observability-preview: ## Print the Docker/SSH-free observability sequence
	./tools/observability.sh --preview
swarm-validate: ## Validate the v3 HA descriptor and local files
	./tools/swarm.sh validate
swarm-render: ## Render the v3 HA stack, infra skeletons, jobs, and bootstrap
	./tools/swarm.sh render
swarm-bootstrap: ## Create objects, label nodes, migrate, and deploy on a manager
	./tools/swarm.sh bootstrap
swarm-status: ## Show the stack and the nodes labelled for this deployment
	./tools/swarm.sh status
swarm-upgrade: ## Snapshot, render, and roll the stack forward
	./tools/swarm.sh upgrade
swarm-rollback: ## Redeploy the last snapshot; never removes the stack or data
	./tools/swarm.sh rollback
swarm-verify: ## Check the ingress, image digest, and local files
	./tools/swarm.sh verify

release-preview: ## Print the Docker/network-free release sequence and tool pins
	./tools/release.sh --preview
release-pin: ## Pin a release image into a descriptor (DESCRIPTOR= REF= DIGEST=)
	@if [ -z "$(DESCRIPTOR)" ] || [ -z "$(REF)" ] || [ -z "$(DIGEST)" ]; then echo "release-pin: set DESCRIPTOR, REF, and DIGEST; the sample/lab fixture is not overwritten"; exit 2; fi
	./tools/release.sh pin --descriptor "$(DESCRIPTOR)" --reference "$(REF)" --digest "$(DIGEST)"
release-verify: ## Historical signed-digest verification (REF= reference@digest; unsigned boundary ADR-PC-001)
	@if [ -z "$(REF)" ]; then echo "release-verify: set REF to reference@sha256:..."; exit 2; fi
	./tools/release.sh verify "$(REF)"

remote: stack-check ## Start with only :8080 published and a bearer token
	QR_SECRETS_DIR="$(abspath $(SECRETS_DIR))" QR_PKI_DIR="$(abspath $(PKI_DIR))" COMPOSE="$(COMPOSE)" ./tools/remote.sh

token: ## Print a new bearer token
	./tools/token.sh

backup: ## Dump Postgres and mirror the object store
	QR_SECRETS_DIR="$(abspath $(SECRETS_DIR))" QR_PKI_DIR="$(abspath $(PKI_DIR))" ./tools/backup.sh

restore: ## Restore an archive into a clean stack (make restore FILE=<archive>)
	@if [ -z "$(FILE)" ]; then echo "restore: set FILE to the archive path, for example make restore FILE=backup.tar.gz" >&2; exit 2; fi
	QR_SECRETS_DIR="$(abspath $(SECRETS_DIR))" QR_PKI_DIR="$(abspath $(PKI_DIR))" ./tools/restore.sh "$(FILE)"

dev-web: ## Run the web client dev server against localhost:8080
	@command -v bun >/dev/null || { echo "dev-web: Bun is required to run the web client (https://bun.sh)." >&2; exit 1; }
	@if [ ! -d apps/web/node_modules ]; then (cd apps/web && bun install --frozen-lockfile); fi
	cd apps/web && bun run dev
