#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
app=".build/ZBS Mouse.app/Contents"
binary=$(stat -f '%z' "$app/MacOS/ZBSMouse")
icon=$(stat -f '%z' "$app/Resources/Mouse.icns")
total=$(find "$app" -type f -exec stat -f '%z' {} + | awk '{s+=$1} END{print s}')
rest=$((total-binary-icon))
export LC_ALL=C
printf 'App %d bytes, executable %d, icon %d, other %d\n' "$total" "$binary" "$icon" "$rest"
awk -v total="$total" -v binary="$binary" -v icon="$icon" -v rest="$rest" '
function bar(y,name,bytes,color) {
    printf "<text x=\"34\" y=\"%d\">%s</text>\n",y,name
    printf "<rect x=\"254\" y=\"%d\" width=\"%.2f\" height=\"20\" rx=\"4\" fill=\"%s\"/>\n",y-16,406*bytes/largest,color
    printf "<text x=\"772\" y=\"%d\" text-anchor=\"end\">%.1f kB</text>\n",y,bytes/1000
}
BEGIN {
    largest = binary > icon ? binary : icon
    if (rest>largest) largest=rest
    print "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 810 218\" width=\"810\" role=\"img\">"
    print "<title>ZBS Mouse · macOS Universal</title><rect width=\"810\" height=\"218\" rx=\"20\" fill=\"#171834\"/>"
    print "<g fill=\"#F4F3FF\" font-family=\"system-ui,sans-serif\" font-size=\"17\">"
    printf "<text x=\"34\" y=\"42\" font-size=\"22\" font-weight=\"600\">ZBS Mouse.app</text><text x=\"772\" y=\"42\" text-anchor=\"end\" font-weight=\"600\">arm64 + x86_64 · %.2f MB</text>\n",total/1000000
    bar(91,"Mouse.icns",icon,"#B5AAFF")
    bar(137,"MacOS/ZBSMouse",binary,"#6BFFD6")
    bar(183,"Sparkle + resources",rest,"#FFC982")
    print "</g></svg>"
}' > docs/footprint.svg
