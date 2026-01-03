START_TYPES: dict[str, int] = {
    "run": 0,
    "date": 1,
    "time": 2
}

REMINDERS: dict[str, dict[str]] = {
    "example": { # Key, for now isn't used anywhere but might be in the future
        "name": "Example reminder name", # Name
        "desc": "Example reminder description", # Description

        "repeat": 300, # How often should it repeat (in seconds, maximum is 131072s or ~36h)
        "enabled": True, # Should it be shown
        "start_type": START_TYPES["run"], # How should it start showing up (for now only "run" is implemented)

        "start_time": 0, # When should it start (for now it's not implemented and assumed as 0 anyway)
    },
}















import bitarray
import platformdirs
import os

PATH_LIST = [platformdirs.user_data_dir(), "anyksoftware", "reminders", "reminders.store"]
os.makedirs(os.path.join(*PATH_LIST[:-1]), exist_ok=True)
PATH = os.path.join(*PATH_LIST)

FEAT_SEP_BYTE: bytes = b'\xf8'
# REMI_SEP_BYTE: bytes = b'\xf9'

with open(PATH, "w+b") as file:
    # file.write(REMI_SEP_BYTE)
    for key, reminder in REMINDERS.items():
        # file.write(key.encode("utf-8"))
        # file.write(FEAT_SEP_BYTE)

        file.write(reminder["name"].encode("utf-8"))
        file.write(FEAT_SEP_BYTE)

        file.write(reminder["desc"].encode("utf-8"))
        file.write(FEAT_SEP_BYTE)

        bits = bitarray.bitarray()
        tmp = bitarray.bitarray()

        tmp.frombytes(reminder["repeat"].to_bytes(3, "big"))
        tmp = tmp[-17:]
        bits.extend(tmp)
        
        bits.append(reminder["enabled"])

        tmp.clear()
        tmp.frombytes(reminder["start_type"].to_bytes(1, "big"))
        tmp = tmp[-2:]
        bits.extend(tmp)

        bits.extend([0]*4)

        bits.frombytes(reminder["start_time"].to_bytes((8 if reminder["start_type"]==START_TYPES["date"] else 3), "big"))

        file.write(bits)