with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'r') as f:
    lines = f.readlines()

# Show line 436 with character details
line = lines[435]
print("Line 436 repr:")
print(repr(line))
print()

# Find the problematic section
import re
# Find "recommended_fixes" line
match = re.search(r'recommended_fixes.*', line)
if match:
    snippet = match.group(0)
    print("Snippet:")
    print(repr(snippet))
