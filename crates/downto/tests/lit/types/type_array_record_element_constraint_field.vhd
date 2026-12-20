-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.rec : record (data)
-- CHECK-NEXT: implicit "=" [work.p.rec, work.p.rec return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.rec, work.p.rec return std.standard.boolean]
-- CHECK-NEXT: field work.p.rec.data : std.standard.bit_vector
-- CHECK-NEXT: subtype work.p.rec8 : work.p.rec(data(7 downto 0))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    data : bit_vector;
  end record;
  subtype rec8 is rec(data(7 downto 0));
end;
