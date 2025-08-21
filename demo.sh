#!/bin/bash

# DirSeeker Demo Script
# Made with love by n0vember

echo "🎯 DirSeeker Demo"
echo "=================="
echo ""

# Check if dirseeker is available
if ! command -v dirseeker &> /dev/null; then
    if [ -f "./target/release/dirseeker" ]; then
        DIRSEEKER="./target/release/dirseeker"
    else
        echo "❌ DirSeeker not found. Please run ./install.sh first"
        exit 1
    fi
else
    DIRSEEKER="dirseeker"
fi

echo "1️⃣  Basic scan with progress bar:"
echo "   $DIRSEEKER --url http://httpbin.org --wordlist wordlist.txt --threads 5"
echo ""

echo "2️⃣  Quiet mode (no progress bar):"
echo "   $DIRSEEKER --url http://httpbin.org --wordlist wordlist.txt --quiet"
echo ""

echo "3️⃣  With file extensions:"
echo "   $DIRSEEKER --url http://httpbin.org --wordlist wordlist.txt --ext html,json,txt --quiet"
echo ""

echo "4️⃣  Custom headers:"
echo "   $DIRSEEKER --url http://httpbin.org --wordlist wordlist.txt --header 'User-Agent: CustomBot/1.0' --quiet"
echo ""

echo "5️⃣  JSON output:"
echo "   $DIRSEEKER --url http://httpbin.org --wordlist wordlist.txt --output results.json --json-output --quiet"
echo ""

echo "6️⃣  Status code filtering:"
echo "   $DIRSEEKER --url http://httpbin.org --wordlist wordlist.txt --status 200,301 --quiet"
echo ""

echo "7️⃣  Rate limiting:"
echo "   $DIRSEEKER --url http://httpbin.org --wordlist wordlist.txt --delay 100 --threads 2 --quiet"
echo ""

echo "🚀 Run any of these commands to see DirSeeker in action!"
echo ""
echo "📖 For more options: $DIRSEEKER --help"
