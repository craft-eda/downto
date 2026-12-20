-- A deferred constant and its full declaration are both typed.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.width : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: constant work.p(body).width : std.standard.natural (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant width : natural;
end;
package body p is
  constant width : natural := 8;
end;
