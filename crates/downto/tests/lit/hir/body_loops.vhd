-- Loops: forever, while and for, with next and exit.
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
-- CHECK-NEXT: loop
-- CHECK-NEXT: exit
-- CHECK-NEXT: while (= s '1') loop
-- CHECK-NEXT: next when (= t '0')
-- CHECK-NEXT: for parameter i in (to 0 3) loop
-- CHECK-NEXT: signal-assign (apply v i) <= ['0']
-- CHECK-NEXT: for parameter j in v'range loop
-- CHECK-NEXT: exit when (= (apply v j) '1')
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
    loop
      exit;
    end loop;
    while s = '1' loop
      next when t = '0';
    end loop;
    for i in 0 to 3 loop
      v(i) <= '0';
    end loop;
    for j in v'range loop
      exit when v(j) = '1';
    end loop;
    wait;
  end process;
end architecture;
