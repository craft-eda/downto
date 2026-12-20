-- Force and release with optional force modes.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: 1 signal t : (subtype bit)
-- CHECK-NEXT: 2 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: process
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: force s <= '1'
-- CHECK-NEXT: force in s <= '0'
-- CHECK-NEXT: force out t <= s
-- CHECK-NEXT: release s
-- CHECK-NEXT: release out t
-- CHECK-NEXT: wait
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  process
  begin
    s <= force '1';
    s <= force in '0';
    t <= force out s;
    s <= release;
    t <= release out;
    wait;
  end process;
end architecture;
