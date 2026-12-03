"""JSON型を保つ小さい差分関数。出力を省略しない。"""


def differences(old, new, pointer=""):
    if type(old) is not type(new):
        return [dict(pointer=pointer, old=old, c3=new)]
    if isinstance(old, dict):
        rows = []
        for key in sorted(old.keys() | new.keys()):
            if key not in old or key not in new:
                rows.append(dict(pointer=pointer + "/" + key, old=old.get(key), c3=new.get(key), presence_changed=True))
            else:
                rows.extend(differences(old[key], new[key], pointer + "/" + key))
        return rows
    if isinstance(old, list):
        if len(old) != len(new):
            return [dict(pointer=pointer, old=old, c3=new)]
        return [row for index, (left, right) in enumerate(zip(old, new))
                for row in differences(left, right, pointer + "/" + str(index))]
    return [] if old == new else [dict(pointer=pointer, old=old, c3=new)]
