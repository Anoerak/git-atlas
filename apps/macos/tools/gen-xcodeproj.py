#!/usr/bin/env python3
"""Writes App/GitAtlas.xcodeproj. No project generator is installed, so the project file is made here.

The app's sources are a synchronized folder (App/GitAtlas): a new Swift file is part of the target without touching
the project. GitAtlasKit is the local package next to it. Signing is automatic; the team is given on the command line
(DEVELOPMENT_TEAM=<id>), never stored in the project.
Run: python3 -I tools/gen-xcodeproj.py
"""
import hashlib
import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "App", "GitAtlas.xcodeproj")
NAME = "GitAtlas"
BUNDLE_ID = "dev.gitatlas.GitAtlas"
# The languages of the string catalogs, the same fifteen as the Linux app.
LANGUAGES = ["da", "de", "es", "fi", "fr", "is", "it", "ja", "ko", "nb", "nl", "pt-BR", "ru", "sv", "zh-Hans"]


def uid(name):
    return hashlib.md5(name.encode()).hexdigest()[:24].upper()


def q(v):
    v = str(v)
    return v if re.fullmatch(r"[A-Za-z0-9_./$]+", v) else '"' + v.replace('"', '\\"') + '"'


def obj(d, ind="\t\t\t"):
    lines = ["{"]
    for k, v in d.items():
        if isinstance(v, dict):
            lines.append(f"{ind}\t{k} = {obj(v, ind + chr(9))};")
        elif isinstance(v, list):
            lines.append(f"{ind}\t{k} = (")
            lines += [f"{ind}\t\t{q(i)}," for i in v]
            lines.append(f"{ind}\t);")
        else:
            lines.append(f"{ind}\t{k} = {q(v)};")
    lines.append(f"{ind}" + "}")
    return "\n".join(lines)


O = {}


def add(name, isa, d):
    i = uid(name)
    O[i] = (isa, {"isa": isa, **d})
    return i


product = add("product", "PBXFileReference", {"explicitFileType": "wrapper.application", "includeInIndex": 0, "path": f"{NAME}.app", "sourceTree": "BUILT_PRODUCTS_DIR"})
EXT_NAME = "GitAtlasWidgets"
ext_product = add("ext_product", "PBXFileReference", {"explicitFileType": "wrapper.app-extension", "includeInIndex": 0, "path": f"{EXT_NAME}.appex", "sourceTree": "BUILT_PRODUCTS_DIR"})
sources = add("sources", "PBXFileSystemSynchronizedRootGroup", {"path": NAME, "sourceTree": "<group>"})
ext_sources = add("ext_sources", "PBXFileSystemSynchronizedRootGroup", {"path": EXT_NAME, "sourceTree": "<group>"})
products = add("products", "PBXGroup", {"children": [product, ext_product], "name": "Products", "sourceTree": "<group>"})
main_group = add("main_group", "PBXGroup", {"children": [sources, ext_sources, products], "sourceTree": "<group>"})

package = add("package", "XCLocalSwiftPackageReference", {"relativePath": "../GitAtlasKit"})
kit = add("kit", "XCSwiftPackageProductDependency", {"productName": "GitAtlasKit"})
kit_build = add("kit_build", "PBXBuildFile", {"productRef": kit})
kit_ext = add("kit_ext", "XCSwiftPackageProductDependency", {"productName": "GitAtlasKit"})
kit_ext_build = add("kit_ext_build", "PBXBuildFile", {"productRef": kit_ext})
ext_embed_file = add("ext_embed_file", "PBXBuildFile", {"fileRef": ext_product, "settings": {"ATTRIBUTES": ["RemoveHeadersOnCopy"]}})

src_phase = add("src_phase", "PBXSourcesBuildPhase", {"buildActionMask": 2147483647, "files": [], "runOnlyForDeploymentPostprocessing": 0})
fw_phase = add("fw_phase", "PBXFrameworksBuildPhase", {"buildActionMask": 2147483647, "files": [kit_build], "runOnlyForDeploymentPostprocessing": 0})
res_phase = add("res_phase", "PBXResourcesBuildPhase", {"buildActionMask": 2147483647, "files": [], "runOnlyForDeploymentPostprocessing": 0})
embed_phase = add("embed_phase", "PBXCopyFilesBuildPhase", {"buildActionMask": 2147483647, "dstPath": "", "dstSubfolderSpec": 13, "files": [ext_embed_file], "name": "Embed Foundation Extensions", "runOnlyForDeploymentPostprocessing": 0})
ext_src_phase = add("ext_src_phase", "PBXSourcesBuildPhase", {"buildActionMask": 2147483647, "files": [], "runOnlyForDeploymentPostprocessing": 0})
ext_fw_phase = add("ext_fw_phase", "PBXFrameworksBuildPhase", {"buildActionMask": 2147483647, "files": [kit_ext_build], "runOnlyForDeploymentPostprocessing": 0})
ext_res_phase = add("ext_res_phase", "PBXResourcesBuildPhase", {"buildActionMask": 2147483647, "files": [], "runOnlyForDeploymentPostprocessing": 0})

COMMON = {
    "SDKROOT": "macosx",
    "MACOSX_DEPLOYMENT_TARGET": "27.0",
    "SWIFT_VERSION": "6.0",
    "CLANG_ENABLE_MODULES": "YES",
    "ENABLE_USER_SCRIPT_SANDBOXING": "YES",
    "SWIFT_EMIT_LOC_STRINGS": "YES",
    "LOCALIZATION_PREFERS_STRING_CATALOGS": "YES",
}
APP = {
    "PRODUCT_BUNDLE_IDENTIFIER": BUNDLE_ID,
    "PRODUCT_NAME": NAME,
    "GENERATE_INFOPLIST_FILE": "YES",
    "ASSETCATALOG_COMPILER_APPICON_NAME": "AppIcon",
    "INFOPLIST_KEY_CFBundleDisplayName": "Git Atlas",
    "INFOPLIST_KEY_LSApplicationCategoryType": "public.app-category.developer-tools",
    "MARKETING_VERSION": "1.0.0",
    "CURRENT_PROJECT_VERSION": "11",
    "CODE_SIGN_STYLE": "Automatic",
    "CODE_SIGN_IDENTITY": "Apple Development",
    "CODE_SIGN_ENTITLEMENTS": "GitAtlas.entitlements",
    "INFOPLIST_FILE": "GitAtlas-Info.plist",
    "ENABLE_APP_SANDBOX": "NO",
    "ENABLE_HARDENED_RUNTIME": "YES",
    "SWIFT_DEFAULT_ACTOR_ISOLATION": "MainActor",
    "SWIFT_APPROACHABLE_CONCURRENCY": "YES",
    "LD_RUNPATH_SEARCH_PATHS": "$(inherited) @executable_path/../Frameworks",
}

# The sandboxed widget extension: it only reads the snapshot the app writes into the app group. It is not given the app's
# default main-actor isolation, because WidgetKit calls its providers from its own queues.
EXT = {
    "PRODUCT_BUNDLE_IDENTIFIER": BUNDLE_ID + ".widgets",
    "PRODUCT_NAME": EXT_NAME,
    "GENERATE_INFOPLIST_FILE": "NO",
    "INFOPLIST_FILE": "GitAtlasWidgets-Info.plist",
    "MARKETING_VERSION": "1.0.0",
    "CURRENT_PROJECT_VERSION": "11",
    "CODE_SIGN_STYLE": "Automatic",
    "CODE_SIGN_IDENTITY": "Apple Development",
    "CODE_SIGN_ENTITLEMENTS": "GitAtlasWidgets.entitlements",
    "ENABLE_HARDENED_RUNTIME": "YES",
    "SKIP_INSTALL": "YES",
    "APPLICATION_EXTENSION_API_ONLY": "YES",
    "LD_RUNPATH_SEARCH_PATHS": "$(inherited) @executable_path/../Frameworks @executable_path/../../../../Frameworks",
}


def cfg(name, settings):
    return add(name, "XCBuildConfiguration", {"name": name.split(":")[-1], "buildSettings": settings})


def cfglist(name, ids):
    return add(name, "XCConfigurationList", {"buildConfigurations": ids, "defaultConfigurationIsVisible": 0, "defaultConfigurationName": "Release"})


proj_cfgs = [
    cfg("proj:Debug", {**COMMON, "SWIFT_OPTIMIZATION_LEVEL": "-Onone", "SWIFT_ACTIVE_COMPILATION_CONDITIONS": "DEBUG", "ONLY_ACTIVE_ARCH": "YES", "DEBUG_INFORMATION_FORMAT": "dwarf"}),
    cfg("proj:Release", {**COMMON, "SWIFT_COMPILATION_MODE": "wholemodule", "DEBUG_INFORMATION_FORMAT": "dwarf-with-dsym"}),
]
target_cfgs = [cfg("target:Debug", APP), cfg("target:Release", APP)]
ext_cfgs = [cfg("ext:Debug", EXT), cfg("ext:Release", EXT)]

ext_target = add("ext_target", "PBXNativeTarget", {
    "buildConfigurationList": cfglist("ext_list", ext_cfgs),
    "buildPhases": [ext_src_phase, ext_fw_phase, ext_res_phase],
    "buildRules": [],
    "dependencies": [],
    "fileSystemSynchronizedGroups": [ext_sources],
    "name": EXT_NAME,
    "packageProductDependencies": [kit_ext],
    "productName": EXT_NAME,
    "productReference": ext_product,
    "productType": "com.apple.product-type.app-extension",
})
ext_proxy = add("ext_proxy", "PBXContainerItemProxy", {"containerPortal": uid("project"), "proxyType": 1, "remoteGlobalIDString": ext_target, "remoteInfo": EXT_NAME})
ext_dep = add("ext_dep", "PBXTargetDependency", {"target": ext_target, "targetProxy": ext_proxy})

target = add("target", "PBXNativeTarget", {
    "buildConfigurationList": cfglist("target_list", target_cfgs),
    "buildPhases": [src_phase, fw_phase, res_phase, embed_phase],
    "buildRules": [],
    "dependencies": [ext_dep],
    "fileSystemSynchronizedGroups": [sources],
    "name": NAME,
    "packageProductDependencies": [kit],
    "productName": NAME,
    "productReference": product,
    "productType": "com.apple.product-type.application",
})

project = add("project", "PBXProject", {
    "attributes": {"BuildIndependentTargetsInParallel": 1, "LastSwiftUpdateCheck": 2730, "LastUpgradeCheck": 2730, "TargetAttributes": {target: {"CreatedOnToolsVersion": "27.0"}, ext_target: {"CreatedOnToolsVersion": "27.0"}}},
    "buildConfigurationList": cfglist("proj_list", proj_cfgs),
    "compatibilityVersion": "Xcode 16.0",
    "developmentRegion": "en",
    "hasScannedForEncodings": 0,
    "knownRegions": ["en", "Base", *LANGUAGES],
    "mainGroup": main_group,
    "packageReferences": [package],
    "productRefGroup": products,
    "projectDirPath": "",
    "projectRoot": "",
    "targets": [target, ext_target],
})

out = ["// !$*UTF8*$!", "{", "\tarchiveVersion = 1;", "\tclasses = {", "\t};", "\tobjectVersion = 77;", "\tobjects = {"]
for isa in sorted({v[0] for v in O.values()}):
    out.append(f"\n/* Begin {isa} section */")
    out += [f"\t\t{i} = {obj(d)};" for i, (k, d) in sorted(O.items()) if k == isa]
    out.append(f"/* End {isa} section */")
out += ["\t};", f"\trootObject = {project};", "}", ""]
os.makedirs(OUT, exist_ok=True)
open(os.path.join(OUT, "project.pbxproj"), "w").write("\n".join(out))
print("written", len(O), "objects to", os.path.relpath(OUT, ROOT))
