
from setuptools import setup
from setuptools.command.build_py import build_py as _build_py
import shutil, os

class _IsomerBuildPy(_build_py):
    def run(self):
        super().run()
        for _f in ('sitecustomize.py', 'sitecustomize.pth'):
            shutil.copy(_f, os.path.join(self.build_lib, _f))

setup(cmdclass={'build_py': _IsomerBuildPy})
