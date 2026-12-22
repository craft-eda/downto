-- An attribute name whose prefix is a type declared by an incomplete type
-- declaration, as a type mark before the full declaration, is DT0306 once,
-- at the attribute name, and not again at its prefix (LRM 5.4.2). 'SUBTYPE
-- of a type is DT0330 as well.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:53..62: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:53..62: error[DT0330]: the prefix of 'subtype must be an object
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a'subtype;
  type a is ('0', '1');
end;
