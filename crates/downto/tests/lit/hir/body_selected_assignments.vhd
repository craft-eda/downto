-- Selected signal and variable assignments, plain and matching.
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
-- CHECK-NEXT: 0 variable x : (subtype integer)
-- CHECK-NEXT: signal-assign s select v
-- CHECK-NEXT: ['1'] when "0000"
-- CHECK-NEXT: ['0'] when others
-- CHECK-NEXT: signal-assign s select? v
-- CHECK-NEXT: ['1'] when "1---"
-- CHECK-NEXT: ['0'] when others
-- CHECK-NEXT: variable-assign x select t
-- CHECK-NEXT: 1 when '1'
-- CHECK-NEXT: 0 when others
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
    variable x : integer;
  begin
    with v select s <= '1' when "0000", '0' when others;
    with v select? s <= '1' when "1---", '0' when others;
    with t select x := 1 when '1', 0 when others;
    wait;
  end process;
end architecture;
