class MemoryStore:
    """Records in a dictionary: by kind, then by id."""

    def __init__(self):
        self._data = {}

    def put(self, kind, record):
        self._data.setdefault(kind, {})[record.id] = record

    def get(self, kind, id):
        return self._data.get(kind, {}).get(id)

    def all(self, kind):
        return list(self._data.get(kind, {}).values())

    def next_id(self, kind):
        return len(self._data.get(kind, {})) + 1
