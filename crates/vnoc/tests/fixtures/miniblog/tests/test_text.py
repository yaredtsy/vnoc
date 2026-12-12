from blog.text import clean_text


def test_clean_text():
    assert clean_text("  a   b\n c ") == "a b c"
