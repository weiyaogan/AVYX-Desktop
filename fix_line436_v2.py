with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'r') as f:
    lines = f.readlines()

# Line 436 (0-indexed: 435)
old_line = lines[435]
print("Old line 436:")
print(repr(old_line))

# Build the corrected line
# We need {{"step" to become {{{\"step\" (add { and escape the quote)
new_line = old_line.replace('{{"step": 1,', '{{{\"step\": 1,', 1)
print("New line 436:")
print(repr(new_line))

lines[435] = new_line

with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'w') as f:
    f.writelines(lines)

print("Done!")
