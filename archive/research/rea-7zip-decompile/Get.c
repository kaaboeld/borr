function Get @ 100033a78


/* NWindows::NSystem::CProcessAffinity::Get() */

undefined8 __thiscall NWindows::NSystem::CProcessAffinity::Get(CProcessAffinity *this)

{
  long lVar1;
  
  lVar1 = _sysconf(0x39);
  if (lVar1 < 2) {
    lVar1 = 1;
  }
  *(int *)this = (int)lVar1;
  return 1;
}

