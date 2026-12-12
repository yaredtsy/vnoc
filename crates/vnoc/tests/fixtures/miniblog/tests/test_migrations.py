import importlib
from pathlib import Path


def test_the_migrations_run_in_order():
    folder = Path(__file__).parent.parent / "migrations"
    names = sorted(path.stem for path in folder.glob("0*.py"))
    assert names == ["0001_users", "0002_posts", "0003_comments"]
    schema = {}
    for name in names:
        importlib.import_module(f"migrations.{name}").upgrade(schema)
    assert list(schema) == ["user", "post", "comment"]
    assert "title" in schema["post"]
