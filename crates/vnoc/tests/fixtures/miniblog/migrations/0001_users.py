def upgrade(schema):
    schema["user"] = ["id", "name"]


def downgrade(schema):
    del schema["user"]
