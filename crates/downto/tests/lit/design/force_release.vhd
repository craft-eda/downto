-- Force and release assignments with the value each is of: the effective
-- value where the mode is `in` or the target is no port, or one of mode in;
-- the driving value where it is `out`, or the target is a port of another
-- mode (DS-9, LRM 10.5.2.1). The conditional and selected forms are if and
-- case statements (LRM 10.5.3, 10.5.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list n at
-- CHECK-NEXT: variable k : type 1 at
-- CHECK-NEXT: s <= force in '1'
-- CHECK-NEXT: s <= force in i
-- CHECK-NEXT: s <= force out '0'
-- CHECK-NEXT: i <= force in '1'
-- CHECK-NEXT: o <= force out '1'
-- CHECK-NEXT: o <= force in '1'
-- CHECK-NEXT: io <= force out '1'
-- CHECK-NEXT: b <= force out '1'
-- CHECK-NEXT: v(k) <= force in i
-- CHECK-NEXT: if (i = '1') : type 4
-- CHECK-NEXT: s <= force in '1'
-- CHECK-NEXT: elsif (k = 3) : type 4
-- CHECK-NEXT: s <= force in '0'
-- CHECK-NEXT: chosen: case n
-- CHECK-NEXT: when 1 to 3
-- CHECK-NEXT: v <= force out "01" (1 to 2)
-- CHECK-NEXT: when others
-- CHECK-NEXT: v <= force out (others => i) : type 2
-- CHECK-NEXT: s <= release in
-- CHECK-NEXT: given_back: s <= release out
-- CHECK-NEXT: o <= release out
-- CHECK-NEXT: i <= release in
-- CHECK-NEXT: o <= release in
-- FILE: t.vhd
entity top is
  port (i : in bit; o : out bit; io : inout bit; b : buffer bit; n : in natural);
end entity;
architecture rtl of top is
  signal s : bit;
  signal v : bit_vector(1 to 2);
begin
  p : process (n)
    variable k : natural;
  begin
    s <= force '1';
    s <= force in i;
    s <= force out '0';
    i <= force '1';
    o <= force '1';
    o <= force in '1';
    io <= force '1';
    b <= force '1';
    v(k) <= force i;
    s <= force '1' when i = '1' else '0' when k = 3;
    chosen : with n select
      v <= force out "01" when 1 to 3, (others => i) when others;
    s <= release;
    given_back : s <= release out;
    o <= release;
    i <= release;
    o <= release in;
  end process;
end architecture;
