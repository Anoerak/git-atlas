# Git, GitHub, writer and check targets come from the kit; the builds of each app are below.

include kit/make/kit.mk

##@ Build and test

vscode-build: ## Build the VS Code extension
	@cd apps/vscode && $(CURDIR)/kit/scripts/notify.sh "make $@" npm run build

vscode-test: ## Test the VS Code extension
	@cd apps/vscode && $(CURDIR)/kit/scripts/notify.sh "make $@" npm test

macos-test: ## Test the macOS Kit
	@cd apps/macos/GitAtlasKit && $(CURDIR)/kit/scripts/notify.sh "make $@" swift test

linux-test: ## Test the Linux core
	@cd apps/linux && $(CURDIR)/kit/scripts/notify.sh "make $@" cargo test -p atlas-core
