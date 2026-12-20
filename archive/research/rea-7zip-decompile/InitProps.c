function InitProps @ 10009d0d8
requested InitProps


/* NArchive::N7z::COutHandler::InitProps() */

void __thiscall NArchive::N7z::COutHandler::InitProps(COutHandler *this)

{
  CMultiMethodProps::Init((CMultiMethodProps *)this);
  *(undefined2 *)(this + 0x94) = 0;
  *(undefined2 *)(this + 0x98) = 1;
  *(undefined4 *)(this + 0x9a) = 0;
  *(undefined4 *)(this + 0xa0) = 0xffffffff;
  *(undefined4 *)(this + 0xa4) = 0x10000;
  *(undefined8 *)(this + 0x80) = 0xffffffffffffffff;
  *(undefined8 *)(this + 0x88) = 0xffffffffffffffff;
  *(undefined4 *)(this + 0x90) = 0x1000000;
  *(undefined4 *)(this + 0xa8) = 0x8fd;
  *(undefined4 *)(this + 0xb8) = 0;
  *(undefined4 *)(this + 200) = 0;
  return;
}

