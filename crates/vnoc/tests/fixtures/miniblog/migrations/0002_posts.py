def upgrade(schema):
    schema["post"] = ["id", "author_id", "title", "body", "tags"]


def downgrade(schema):
    del schema["post"]
