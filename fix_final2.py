with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'r') as f:
    lines = f.readlines()

# Line 436 (0-indexed 435)
line = lines[435]
print("Current line 436:")
print(repr(line))

# Replace {{{\"step\" with {{"step" 
# {{ -> {, then "step" -> "step" (literal inside string)
# Result: {"step" (correct JSON)
new_line = line.replace(r'{{{\"step\": 1,', r'{{"step": 1,', 1)
print("New line 436:")
print(repr(new_line))

if new_line != line:
    lines[435] = new_line
    with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'w') as f:
        f.writelines(lines)
    print("SUCCESS: Line 436 updated")
else:
    print("ERROR: Line was not changed - pattern not found")
