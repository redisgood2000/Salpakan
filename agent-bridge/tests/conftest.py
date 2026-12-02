from pathlib import Path
import sys

# Make the bridge package importable whether pytest is launched from the
# repository root or from agent-bridge/.
BRIDGE_ROOT = Path(__file__).resolve().parents[1]
if str(BRIDGE_ROOT) not in sys.path:
    sys.path.insert(0, str(BRIDGE_ROOT))
