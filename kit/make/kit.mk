# Generic git, GitHub and AI writer targets. Include it from the repository's Makefile:
#   include kit/make/kit.mk
# The rules of the project live in kit.config.sh, your accounts in kit.local.sh.

KIT := $(patsubst %/make/,%,$(dir $(lastword $(MAKEFILE_LIST))))
KIT_NOTIFY = bash $(KIT)/scripts/notify.sh "make $@"
FX := bash $(KIT)/scripts/fancy.sh

.DEFAULT_GOAL := help
.PHONY: help branch commit pr pr-dry-run release release-dry-run writer-setup copilot-setup claude-setup \
        github-setup precommit install-hooks uninstall-hooks review-gate agent-context agent-models todo \
        doctor stats status

##@ Start here

help: ## Show this menu
	@$(FX) help $(MAKEFILE_LIST)

doctor: ## Check that your machine is ready: tools, GitHub sign-in, identity, hooks
	@$(FX) doctor

status: ## Branch, sync with its upstream, and what is changed
	@$(FX) status

stats: ## Lines of code per language, with bars
	@$(FX) stats

##@ Git workflow

branch: ## Create a branch named user/type/module/#issue_description, Copilot or Claude can suggest it
	@bash $(KIT)/scripts/branch/form.sh

commit: ## Stage files and write a commit message in the project format
	@bash $(KIT)/scripts/commit/form.sh

pr: ## Open a pull request with a valid title, description, assignee and reviewer
	@bash $(KIT)/scripts/pr/form.sh

pr-dry-run: ## Try make pr without pushing or opening anything
	@bash $(KIT)/scripts/pr/form.sh --dry-run

release: ## Release the checked out commit
	@bash $(KIT)/scripts/release/form.sh

release-dry-run: ## Try make release without changing anything on GitHub
	@bash $(KIT)/scripts/release/form.sh --dry-run

##@ Setup

writer-setup: ## Install and sign in to Copilot or Claude
	@bash $(KIT)/scripts/writer/setup.sh

copilot-setup: ## Same, for GitHub Copilot CLI
	@bash $(KIT)/scripts/writer/setup.sh copilot

claude-setup: ## Same, for Claude Code
	@bash $(KIT)/scripts/writer/setup.sh claude

github-setup: ## Write the PR Title workflow, PR template, Copilot instructions and git guard into .github
	@bash $(KIT)/scripts/github-setup.sh

##@ Checks

precommit: ## Run the checks of kit.config.sh that the changes affect, concurrently (ALL=1 runs all)
	@ALL=$(ALL) $(KIT_NOTIFY) bash $(KIT)/scripts/precommit/run.sh

install-hooks: ## Run make precommit before every commit
	@hooks=$$(git rev-parse --git-path hooks) && mkdir -p "$$hooks" && \
	 if [ -e "$$hooks/pre-commit" ] && ! cmp -s $(KIT)/scripts/precommit/hook.sh "$$hooks/pre-commit"; then \
	   echo "$$hooks/pre-commit already exists, left untouched." >&2; exit 1; fi && \
	 cp $(KIT)/scripts/precommit/hook.sh "$$hooks/pre-commit" && chmod +x "$$hooks/pre-commit" && \
	 echo "Pre-commit hook installed. Bypass once with git commit --no-verify."

uninstall-hooks: ## Remove the pre-commit hook of the kit
	@hook=$$(git rev-parse --git-path hooks)/pre-commit; \
	 if cmp -s $(KIT)/scripts/precommit/hook.sh "$$hook"; then rm "$$hook" && echo "Removed."; \
	 else echo "No pre-commit hook of the kit to remove."; fi

review-gate: ## List the changed files that need an independent review (BASE=branch)
	@bash $(KIT)/scripts/agent/review-gate.sh $(BASE)

agent-context: ## Check the paths cited by the agent context, and the agents' model lines
	@bash $(KIT)/scripts/agent/check.sh

agent-models: ## Write each agent's model lines from model-policy.md
	@bash $(KIT)/scripts/agent/sync-models.sh

todo: ## Show TODO and FIXME comments
	@git grep -n -E 'TO[D]O|FIX[M]E' -- . ':(exclude)kit' || echo "No TODOs or FIXMEs found."
