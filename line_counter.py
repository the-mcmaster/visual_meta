import os

# Function to count lines of code in Rust files
def count_rust_lines(directory):
    total_lines = 0
    for root, dirs, files in os.walk(directory):
        for file in files:
            if file.endswith('.rs'):
                with open(os.path.join(root, file), 'r') as f:
                    for line in f:
                        line = line.lstrip()
                        if line == "":
                            continue
                        total_lines += 1
    return total_lines

# Counting lines of Rust code
rust_lines_count = count_rust_lines("/home/eric/Documents/website_makeover4")
print(rust_lines_count)