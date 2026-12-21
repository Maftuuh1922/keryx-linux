import runpy, unittest
from pathlib import Path
from types import SimpleNamespace as N
ui=runpy.run_path(str(Path(__file__).resolve().parents[1]/'desktop/archiso/overlay/usr/share/keryx/install/run-guided.py'))
class Screens(unittest.TestCase):
 def test_review(self):
  c=N(auth_config=N(users=[N(username='guest',password='NEVER_PRINT')]), hostname='box\x1b[2J',timezone='Asia/Jakarta',locale_config=N(kb_layout='us'), disk_config=N(device_modifications=[N(device_path='/dev/vda')]))
  out=ui['review'](c)
  self.assertIn('guest',out);self.assertNotIn('NEVER_PRINT',out); self.assertNotIn('\x1b',out); self.assertIn('/dev/vda',out)
 def test_finish(self):
  self.assertIsNone(ui['finish'](1,120));self.assertIsNone(ui['finish'](0,None));self.assertIn('2 menit 05 detik',ui['finish'](0,125))
if __name__=='__main__': unittest.main()
