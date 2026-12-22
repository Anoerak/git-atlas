#!/bin/bash
# Read only. Prints versions and names, never file contents or secrets. Run it on the Omarchy machine and paste the output.

echo "== system"
grep -E '^(NAME|VERSION_ID|BUILD_ID)=' /etc/os-release
uname -m

echo "== omarchy"
pacman -Q 2>/dev/null | grep -i omarchy
omarchy --version 2>&1 | head -1

echo "== session"
echo "type=$XDG_SESSION_TYPE desktop=$XDG_CURRENT_DESKTOP"
hyprctl version 2>/dev/null | head -1

echo "== shell and toolkits"
pgrep -a quickshell | cut -c1-120
pacman -Q quickshell qt6-base gtk4 libadwaita gtk4-layer-shell libsecret gnome-keyring libnotify 2>&1 | head -12

echo "== d-bus names (notifications, secrets, tray, portals)"
busctl --user list --no-pager 2>/dev/null | awk '{print $1}' | grep -iE 'notif|secret|keyring|StatusNotifier|portal'

echo "== gsettings"
for key in color-scheme gtk-theme icon-theme; do printf '%s=' "$key"; gsettings get org.gnome.desktop.interface "$key" 2>&1; done

echo "== omarchy config (names only)"
ls ~/.config/omarchy 2>&1 | head -20
ls ~/.config/omarchy/plugins ~/.config/omarchy/hooks 2>&1 | head -10

echo "== launcher folders"
ls /usr/share/applications | wc -l
ls ~/.local/share/applications 2>&1 | head -5

echo "== packaging"
command -v flatpak yay paru
flatpak --version 2>&1 | head -1

echo "== toolchains"
for tool in swift cargo rustc go node bun python3; do printf '%s: ' "$tool"; command -v "$tool" || echo none; done
