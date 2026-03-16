#!/bin/bash
# Generate placeholder icons for Tauri development

mkdir -p src-tauri/icons

# Create a simple SVG icon as placeholder
cat > src-tauri/icons/icon.svg << 'EOF'
<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">
  <rect width="512" height="512" fill="#007acc"/>
  <text x="50%" y="50%" dominant-baseline="middle" text-anchor="middle" font-family="sans-serif" font-size="200" fill="white">M</text>
</svg>
EOF

echo "Placeholder icons created. For production, replace with actual icons."
echo "You can use online tools like: https://icon.kitchen"
