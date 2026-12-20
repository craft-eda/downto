-- Conditions keep an explicit condition operator.
-- RUN: downto hir --bodies e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: process
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: if
-- CHECK-NEXT: when (?? s)
-- CHECK-NEXT: null
-- CHECK-NEXT: wait until (?? s)
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  process
  begin
    if ?? s then
      null;
    end if;
    wait until ?? s;
  end process;
end architecture;
