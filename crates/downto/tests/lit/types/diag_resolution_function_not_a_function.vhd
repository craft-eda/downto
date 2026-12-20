-- A resolution function name must denote a function (LRM 4.6).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.r : std.standard.integer
-- CHECK-NEXT: subtype work.p.t : std.standard.bit
-- CHECK-NEXT: t.vhd:57..58: error[DT0218]: r denotes constant r, not a resolution function
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant r : integer := 0;
  subtype t is r bit;
end;
