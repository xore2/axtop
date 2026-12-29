#NOTE: its ai generated
#TODO: rewrite it in rust no ai
from flask import Flask, request
import json
from datetime import datetime

app = Flask(__name__)

@app.route('/api/data', methods=['POST'])
def receive_and_save():
    # 1. Get JSON data from Rust
    data = request.get_json()
    
    if not data:
        return "Invalid JSON", 400

    # 2. Add timestamp
    data['received_at'] = datetime.now().isoformat()
    
    # 3. Write to a file (append mode 'a')
    with open('thermal_logs.jsonl', 'a') as f:
        # Write one line of JSON per entry (JSON Lines format)
        f.write(json.dumps(data) + '\n')
        
    print(f"✅ Saved: {data}")
    return "OK", 200

if __name__ == '__main__':
    app.run(host='127.0.0.1', port=8080)
