function COutHandler @ 10009a488
requested OutHandlerCtor


/* NArchive::N7z::COutHandler::COutHandler() */

COutHandler * __thiscall NArchive::N7z::COutHandler::COutHandler(COutHandler *this)

{
  COutHandler *this_00;
  
  this_00 = (COutHandler *)CMultiMethodProps::CMultiMethodProps((CMultiMethodProps *)this);
  *(undefined2 *)(this_00 + 0x98) = 1;
  *(undefined4 *)(this_00 + 0x9a) = 0;
  *(undefined4 *)(this_00 + 0xa0) = 0xffffffff;
  *(undefined2 *)(this_00 + 0xa4) = 0;
  *(undefined8 *)(this_00 + 0xb8) = 0;
  *(undefined8 *)(this_00 + 0xb0) = 0;
  *(undefined8 *)(this_00 + 200) = 0;
  *(undefined8 *)(this_00 + 0xc0) = 0;
  InitProps7z(this_00);
  return this;
}

