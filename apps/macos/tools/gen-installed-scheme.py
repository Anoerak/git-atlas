#!/usr/bin/env python3
"""Writes an Xcode scheme "GitAtlas (installed)" into the current user's scheme folder.

Building with it copies the app into ~/Applications (tools/install-app.sh) and Run launches that copy. The system starts Live
Activities only for an app that lives in Applications, not for one launched from Xcode's build folder.
The scheme is per user (xcuserdata), so it carries no shared path, and the project's own scheme is left alone.
"""
import getpass, os, re, sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
project = os.path.join(root, "App", "GitAtlas.xcodeproj")
pbx = open(os.path.join(project, "project.pbxproj")).read()
match = re.search(r"(\w{24}) /\* GitAtlas \*/ = \{\n\t\t\tisa = PBXNativeTarget;", pbx)
if not match:
    sys.exit("The app target is not in the project file.")
target = match.group(1)

installed = os.path.expanduser("~/Applications/GitAtlas.app")
install_script = os.path.join(root, "tools", "install-app.sh")
reference = f'''<BuildableReference BuildableIdentifier = "primary" BlueprintIdentifier = "{target}" BuildableName = "GitAtlas.app" BlueprintName = "GitAtlas" ReferencedContainer = "container:GitAtlas.xcodeproj"></BuildableReference>'''
script = f'&quot;{install_script}&quot; &quot;$TARGET_BUILD_DIR/$FULL_PRODUCT_NAME&quot;'

scheme = f'''<?xml version="1.0" encoding="UTF-8"?>
<Scheme LastUpgradeVersion = "2700" version = "1.7">
   <BuildAction parallelizeBuildables = "YES" buildImplicitDependencies = "YES">
      <PostActions>
         <ExecutionAction ActionType = "Xcode.IDEStandardExecutionActionsCore.ExecutionActionType.ShellScriptAction">
            <ActionContent title = "Install in Applications" scriptText = "{script}">
               <EnvironmentBuildable>{reference}</EnvironmentBuildable>
            </ActionContent>
         </ExecutionAction>
      </PostActions>
      <BuildActionEntries>
         <BuildActionEntry buildForTesting = "YES" buildForRunning = "YES" buildForProfiling = "YES" buildForArchiving = "YES" buildForAnalyzing = "YES">{reference}</BuildActionEntry>
      </BuildActionEntries>
   </BuildAction>
   <TestAction buildConfiguration = "Debug" selectedDebuggerIdentifier = "Xcode.DebuggerFoundation.Debugger.LLDB" selectedLauncherIdentifier = "Xcode.DebuggerFoundation.Launcher.LLDB" shouldUseLaunchSchemeArgsEnv = "YES"></TestAction>
   <LaunchAction buildConfiguration = "Debug" selectedDebuggerIdentifier = "Xcode.DebuggerFoundation.Debugger.LLDB" selectedLauncherIdentifier = "Xcode.DebuggerFoundation.Launcher.LLDB" launchStyle = "0" useCustomWorkingDirectory = "NO" ignoresPersistentStateOnLaunch = "NO" debugDocumentVersioning = "YES" debugServiceExtension = "internal" allowLocationSimulation = "YES">
      <PathRunnable runnableDebuggingMode = "0" FilePath = "{installed}"></PathRunnable>
      <MacroExpansion>{reference}</MacroExpansion>
   </LaunchAction>
   <ProfileAction buildConfiguration = "Release" shouldUseLaunchSchemeArgsEnv = "YES" savedToolIdentifier = "" useCustomWorkingDirectory = "NO" debugDocumentVersioning = "YES"></ProfileAction>
   <AnalyzeAction buildConfiguration = "Debug"></AnalyzeAction>
   <ArchiveAction buildConfiguration = "Release" revealArchiveInOrganizer = "YES"></ArchiveAction>
</Scheme>
'''

folder = os.path.join(project, "xcuserdata", f"{getpass.getuser()}.xcuserdatad", "xcschemes")
os.makedirs(folder, exist_ok=True)
path = os.path.join(folder, "GitAtlas (installed).xcscheme")
open(path, "w").write(scheme)
print(f"Wrote {path}")
