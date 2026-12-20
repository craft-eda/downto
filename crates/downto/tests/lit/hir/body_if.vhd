-- If statements keep each branch's condition and statements.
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
-- CHECK-NEXT: if
-- CHECK-NEXT: when (= s '1')
-- CHECK-NEXT: signal-assign t <= ['1']
-- CHECK-NEXT: when (= s '0')
-- CHECK-NEXT: signal-assign t <= ['0']
-- CHECK-NEXT: else
-- CHECK-NEXT: null
-- CHECK-NEXT: if
-- CHECK-NEXT: when (= s '1')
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
    if s = '1' then
      t <= '1';
    elsif s = '0' then
      t <= '0';
    else
      null;
    end if;
    if s = '1' then end if;
    wait;
  end process;
end architecture;
