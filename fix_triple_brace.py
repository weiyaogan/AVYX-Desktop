with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'r') as f:
    content = f.read()

old = '{{{"step": 1, \\"title\\": \\"string\\", \\"instruction\\": \\"string\\", \\"requires_admin\\": true|false, \\"risk_level\\": \\"low\\"|\\"medium\\"|\\"high\\", \\"rollback_steps\\": \\"optional string\\" }}'
new = '{{{\"step\": 1, \\"title\\": \\"string\\", \\"instruction\\": \\"string\\", \\"requires_admin\\": true|false, \\"risk_level\\": \\"low\\"|\\"medium\\"|\\"high\\", \\"rollback_steps\\": \\"optional string\\" }}'

if old in content:
    content = content.replace(old, new, 1)
    with open('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/ai.rs', 'w') as f:
        f.write(content)
    print("SUCCESS: Fixed triple-brace issue")
else:
    print("ERROR: Could not find old string in file")
    # Debug: find all occurrences of "{{"
    import re
    positions = [m.start() for m in re.finditer(r'\{\{', content)]
    print(f"Found {{ at positions: {positions[:20]}")
    for pos in positions[:5]:
        snippet = content[pos:pos+60]
        print(f"  pos {pos}: {repr(snippet)}")
