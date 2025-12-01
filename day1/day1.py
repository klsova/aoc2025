
def day1(rotations):
    n = 100
    start_pos = 50
    count_of_zero = 0

    for rotation in rotations:
        direction = rotation[0]
        distance = int(rotation[1:])

        if direction == "R":
            start_pos = (start_pos + distance) % n
        elif direction == "L":
            start_pos = (start_pos - distance) % n

        if start_pos == 0:
            count_of_zero += 1
            
    return count_of_zero

input_file = r"c:\Users\dange\aoc2025\day1\input.txt"

rotations = open(input_file)

password = day1(rotations)
print(f"Password: {password}")
