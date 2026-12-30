from flask import Flask, request
import struct
import os

app = Flask(__name__)

# Path to store raw binary logs (optional but recommended for debugging)
LOG_FILE = "thermal_raw.bin"

@app.route('/api/heat', methods=['POST'])
def receive_heat():
    # 1. Get raw bytes from body
    data = request.get_data()
    
    # 2. Validate size: Must be exactly 8 bytes (4 for CPU + 4 for GPU)
    if len(data) != 8:
        return f"Invalid packet size: expected 8 bytes, got {len(data)}", 400

    try:
        # 3. Unpack Little-Endian Floats ('<ff')
        # '<' = Little Endian
        # 'f' = float (4 bytes)
        cpu, gpu = struct.unpack('<ff', data)
        
        # 4. Log to console
        print(f"🔥 Received | CPU: {cpu:.2f}°C | GPU: {gpu:.2f}°C")
        
        # 5. Append to binary log file (Optional: for later analysis/UI replay)
        with open(LOG_FILE, 'ab') as f:
            f.write(data)
            
        return "OK", 200
        
    except struct.error as e:
        return f"Unpacking error: {e}", 400

if __name__ == '__main__':
    # Run on all interfaces so ADB reverse or local network can reach it
    # host='0.0.0.0' allows connections from outside localhost if needed
    app.run(host='0.0.0.0', port=8080, debug=False)
