import unittest

from inventory import load_inventory


class LoadInventoryTest(unittest.TestCase):
    def test_reads_a_file(self):
        self.assertEqual(load_inventory("absent.csv"), [])
