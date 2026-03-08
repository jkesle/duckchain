#!/bin/zsh

# create the audio unit directory directly in the default MacOS audio unit directory
export AUDIO_UNIT_DIR=~/Library/Audio/Plug-Ins/Components
mkdir -p "$AUDIO_UNIT_DIR/Duckchain.component/Contents/MacOS"

# copy compiled dynamic lib and rename it
cp target/release/libduckchain.dylib "$AUDIO_UNIT_DIR/Duckchain.component/Contents/MacOS/Duckchain"

# create the required Apple Info.plist property list file
cat << 'EOF' > "$AUDIO_UNIT_DIR/Duckchain.component/Contents/Info.plist"
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>English</string>
    <key>CFBundleExecutable</key>
    <string>Duckchain</string>
    <key>CFBundleIdentifier</key>
    <string>com.joshkesler.duckchain</string>
    <key>CFBundleName</key>
    <string>Duckchain</string>
    <key>CFBundlePackageType</key>
    <string>BNDL</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0.0</string>
    <key>CFBundleVersion</key>
    <string>1.0.0</string>
    <key>AudioComponents</key>
    <array>
        <dict>
            <key>type</key>
            <string>aufx</string>
            <key>subtype</key>
            <string>DckC</string>
            <key>manufacturer</key>
            <string>YRNM</string>
            <key>name</key>
            <string>Josh Kesler: Duckchain</string>
            <key>description</key>
            <string>Flawless sidechain volume ducking</string>
            <key>version</key>
            <integer>65536</integer>
            <key>factoryFunction</key>
            <string>GetPluginFactoryAUV2</string>
        </dict>
    </array>
</dict>
</plist>
EOF

# sign the plugin (MUST DO if using apple silicon)
codesign --force -s - "$AUDIO_UNIT_DIR/Duckchain.component"

# force mac to clear the plugin cache
killall -9 AudioComponentRegistrar


