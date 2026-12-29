# Git, GitHub, writer and check targets come from the kit; the builds of each app are below.

include kit/make/kit.mk

.PHONY: test build vscode-deps vscode-build vscode-test vscode-package vscode-install \
        macos-project macos-build macos-test macos-install linux-build linux-test linux-install github-labels linux-pkg linux-rpm linux-packages

# TEAM=<team id> for the macOS targets (the project never stores one). DEVELOPMENT_TEAM in the environment works too.
TEAM ?= $(DEVELOPMENT_TEAM)
VSIX  = $$(ls -t apps/vscode/*.vsix 2>/dev/null | head -n 1)
# The Fedora release the RPM is built for. Bazzite runs 45, and so does CI.
FEDORA ?= 45
# BUILD_NUMBER=auto numbers the packages by the commit count, so that each is newer than the one built before it (CI does that).
# Stops a macOS-only target on any other system, with a message instead of a cryptic xcodebuild error.
MACOS_ONLY = @if [ "$$(uname -s)" != Darwin ]; then $(FX) bad "make $@ needs macOS"; exit 1; fi

##@ Build and test

test: ## Run every test suite this machine can run
	@$(FX) banner
	@$(FX) step --cd apps/vscode "VS Code tests" -- npm test
	@if [ "$$(uname -s)" = Darwin ]; then $(FX) step --cd apps/macos/GitAtlasKit "macOS Kit tests" -- swift test; \
	 else $(FX) skip "macOS Kit tests" "needs macOS"; fi
	@$(FX) step --cd apps/linux "Linux core tests" -- cargo test -p atlas-core
	@$(FX) done "All test suites passed"

build: ## Build every app this machine can: the VS Code .vsix, plus the macOS app or the Linux binary
	@$(FX) banner
	@$(MAKE) --no-print-directory vscode-package
	@if [ "$$(uname -s)" = Darwin ]; then $(MAKE) --no-print-directory macos-build; \
	 else $(MAKE) --no-print-directory linux-build; fi
	@$(FX) done "Build finished"

##@ VS Code extension

vscode-deps:
	@[ -d apps/vscode/node_modules ] || $(FX) step --cd apps/vscode "Installing VS Code packages" -- npm ci --no-audit --no-fund

vscode-build: vscode-deps ## Bundle the extension into apps/vscode/dist
	@$(FX) step --cd apps/vscode "VS Code build" -- npm run build

vscode-test: vscode-deps ## Test the VS Code extension
	@$(FX) step --cd apps/vscode "VS Code tests" -- npm test

vscode-package: vscode-deps ## Typecheck, build for production and write the .vsix to apps/vscode
	@rm -f apps/vscode/*.vsix
	@$(FX) step --cd apps/vscode "VS Code package (.vsix)" -- npm run package
	@$(FX) ok "$$(ls -t apps/vscode/*.vsix | head -n 1)"

vscode-install: ## Install the newest .vsix in VS Code (run make vscode-package first)
	@[ -n "$(VSIX)" ] || { $(FX) bad "no .vsix yet, run: make vscode-package"; exit 1; }
	@$(FX) step "Installing $$(basename $(VSIX)) in VS Code" -- code --install-extension "$(CURDIR)/$(VSIX)" --force

##@ macOS app

macos-project: ## Generate the Xcode project (it is not stored)
	$(MACOS_ONLY)
	@$(FX) step --cd apps/macos "Generating the Xcode project" -- python3 -I tools/gen-xcodeproj.py

macos-build: macos-project ## Build the app in Debug (TEAM=<team id>)
	$(MACOS_ONLY)
	@$(FX) step --cd apps/macos "macOS app build" -- xcodebuild -project App/GitAtlas.xcodeproj -scheme GitAtlas \
		-configuration Debug $(if $(TEAM),DEVELOPMENT_TEAM=$(TEAM)) -allowProvisioningUpdates build

macos-test: ## Test the macOS Kit
	$(MACOS_ONLY)
	@$(FX) step --cd apps/macos/GitAtlasKit "macOS Kit tests" -- swift test

macos-install: macos-project ## Build Release, zip it to apps/macos/dist and install in ~/Applications (TEAM=<team id>)
	$(MACOS_ONLY)
	@$(FX) step --cd apps/macos "macOS release build and install" -- env $(if $(TEAM),DEVELOPMENT_TEAM=$(TEAM)) tools/build-install.sh

##@ Linux app

linux-build: ## Build the release binary (needs Rust, GTK4 and libadwaita)
	@$(FX) step --cd apps/linux "Linux release build" -- cargo build --release -p atlas-gtk

linux-test: ## Test the Linux core
	@$(FX) step --cd apps/linux "Linux core tests" -- cargo test -p atlas-core

linux-install: ## Build and install for this user, with a launcher entry and icon (no root)
	@$(FX) step --cd apps/linux "Linux build and install" -- tools/install-user.sh

linux-pkg: ## Build the Arch package in apps/linux/packaging/arch/out: makepkg on Arch, else in a container
	@$(FX) step --cd apps/linux "Arch package" -- bash packaging/arch/build-pkg.sh

linux-rpm: ## Build the RPM for Fedora and Bazzite in apps/linux/packaging/fedora/out, in a container (FEDORA=45)
	@$(FX) step --cd apps/linux "RPM for Fedora $(FEDORA)" -- bash packaging/fedora/build-rpm.sh $(FEDORA)

linux-packages: linux-pkg linux-rpm ## Build the Arch package and the RPM, and list them
	@bash apps/linux/packaging/list-packages.sh | sed 's,^,  ,'
	@$(FX) done "Packages built"

##@ GitHub

github-labels: ## Create or update the repository labels from .github/labels.tsv (needs gh and admin rights)
	@bash .github/scripts/sync-labels.sh
