with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'r') as f:
    content = f.read()

# The file has: {{"step": 1, \"title\": ... (mixed escaping)
# We need: {{{\"step\": 1, \"title\": ... (add { and escape "step")
old = r'{{"step": 1, \"title\": \"string\", \"instruction\": \"string\", \"requires_admin\": true|false, \"risk_level\": \"low\"|\"medium\"|\"high\", \"rollback_steps\": \"optional string" }}'
new = r'{{{\"step\": 1, \"title\": \"string\", \"instruction\": \"string\", \"requires_admin\": true|false, \"risk_level\": \"low\"|\"medium\"|\"high\", \"rollback_steps\": \"optional string\" }}'

if old in content:
    content = content.replace(old, new, 1)
    with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'w') as f:
        f.write(content)
    print("Successfully fixed line 436")
else:
    print("ERROR: Could not find the old string")
    import re
    for m in re.finditer(r'\{\{', content):
        start = max(0, m.start() - 5)
        end = min(len(content), m.end() + 80)
        snippet = content[start:end]
        if 'step' in snippet:
            print(f"Found {{ at pos {m.start()}: ...{repr(snippet)}...")
