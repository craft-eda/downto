-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.lim : object std.standard.integer
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT: constant work.q.limit : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package q is
  constant limit : integer := 10;
end;
package p is
  alias lim is work.q.limit;
end;
