-- A for loop declares its parameter in a region of its own, nested in the enclosing one.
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
-- CHECK-NEXT: for parameter i in (to 0 1) loop
-- CHECK-NEXT: for parameter k in v'range loop
-- CHECK-NEXT: null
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
    for i in 0 to 1 loop
      for k in v'range loop
        null;
      end loop;
    end loop;
    wait;
  end process;
end architecture;
