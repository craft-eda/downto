-- A for generate declares its parameter with its range, then its declarations.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label g for-generate
-- CHECK-NEXT: 1 label h for-generate
-- CHECK-NEXT: for-generate g
-- CHECK-NEXT: 0 parameter i in (to 0 3)
-- CHECK-NEXT: 1 signal t : (subtype bit)
-- CHECK-NEXT: for-generate h
-- CHECK-NEXT: 0 parameter j in v'range
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  g : for i in 0 to 3 generate
    signal t : bit;
  begin
    t <= '1';
  end generate;
  h : for j in v'range generate
  end generate;
end architecture;
