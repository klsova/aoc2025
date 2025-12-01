
def day1_part2(rotations):
    n = 100
    start_pos = 50
    count_of_zero = 0

    for rotation in rotations:
        rotation = rotation.strip()
        if not rotation:
            continue

        direction = rotation[0]
        distance = int(rotation[1:])

        if direction == "R":
            distance_to_first_zero = (n - start_pos) % n
            if distance_to_first_zero == 0:
                distance_to_first_zero = n

            if distance >= distance_to_first_zero:
                count_of_zero += 1

                remaining_distance = distance - distance_to_first_zero

                count_of_zero += remaining_distance // n

        elif direction == "L":
            distance_to_first_zero = start_pos % n
            if distance_to_first_zero == 0:
                distance_to_first_zero = n

            if distance >= distance_to_first_zero:
                count_of_zero += 1

                remaining_distance = distance - distance_to_first_zero

                count_of_zero += remaining_distance // n

        if direction == "R":
            start_pos = (start_pos + distance) % n
        elif direction == "L":
            start_pos = (start_pos - distance) % n

    return count_of_zero

input_file = r"c:\Users\dange\aoc2025\day1\input.txt"

rotations = open(input_file)

password = day1_part2(rotations)
print(f"Password: {password}")
