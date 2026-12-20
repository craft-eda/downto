context c is library ieee; end context;
package g is generic (n : natural); end;
package i is new work.g generic map (n => 1);
configuration cfg of lib.top is for rtl end for; end;
vunit v (top) { assert always a; }
-- RUN: downto parse %s 2>&1 | FileCheck %s
-- CHECK: 0..39 Context c
-- CHECK-NEXT: 40..80 Package g
-- CHECK-NEXT: 81..126 PackageInstance i of work.g
-- CHECK-NEXT: 127..180 Configuration cfg of lib.top
-- CHECK-NOT: vunit
-- CHECK-NOT: error
