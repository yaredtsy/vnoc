from blog.models.user import User
from blog.store.memory import MemoryStore
from blog.store.users import get_user, save_user


def test_save_user():
    store = MemoryStore()
    save_user(store, User(1, "ada"))
    assert get_user(store, 1).name == "ada"
    assert get_user(store, 2) is None
