import sys, unittest
sys.path.insert(0, "src")
import greet


class GreetTest(unittest.TestCase):
    def test_greet(self):
        self.assertEqual(greet.greet("Ann"), "Hello, Ann!")


if __name__ == "__main__":
    unittest.main()
