-- Variable assignments: of a name whose index the design gives when it
-- runs, of an aggregate, and with a value converted to the subtype of the
-- target (LRM 10.6.2). The conditional and selected forms are if and case
-- statements with one target (DS-9, LRM 10.6.3, 10.6.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list n at
-- CHECK-NEXT: variable i : type 1 at
-- CHECK-NEXT: variable k : type 1 at
-- CHECK-NEXT: variable b : type 0 at
-- CHECK-NEXT: variable c : type 0 at
-- CHECK-NEXT: variable w : type 3 at
-- CHECK-NEXT: variable r : type 5 at
-- CHECK-NEXT: variable m : type 6 at
-- CHECK-NEXT: i := 3
-- CHECK-NEXT: k := (i + n) : type 8
-- CHECK-NEXT: w := v as type 3
-- CHECK-NEXT: w(i) := a
-- CHECK-NEXT: w(i to (i + 1)) := v(1 downto 0)
-- CHECK-NEXT: m(n).y(k) := b
-- CHECK-NEXT: m(2) := (.0 => b, .1 => "10" (1 downto 0)) : type 10
-- CHECK-NEXT: r := m(n)
-- CHECK-NEXT: (b, c) := "01" (0 to 1)
-- CHECK-NEXT: (.1 => r.y, .0 => c) := m(k)
-- CHECK-NEXT: w := (0 => a, 1 to 2 => '1', others => b) : type 3
-- CHECK-NEXT: chosen: if (a = '1') : type 13
-- CHECK-NEXT: i := 1
-- CHECK-NEXT: elsif (b = '1') : type 13
-- CHECK-NEXT: i := k
-- CHECK-NEXT: else
-- CHECK-NEXT: i := 7
-- CHECK-NEXT: if (a = '1') : type 13
-- CHECK-NEXT: i := 5
-- CHECK-NEXT: case n
-- CHECK-NEXT: when 0 | 4 to 6
-- CHECK-NEXT: c := '1'
-- CHECK-NEXT: when others
-- CHECK-NEXT: c := a
-- FILE: t.vhd
entity top is
  port (a : in bit; v : in bit_vector(3 downto 0); n : in natural);
end entity;
architecture rtl of top is
  type pair is record
    x : bit;
    y : bit_vector(1 downto 0);
  end record;
  type pairs is array (natural range <>) of pair;
begin
  p : process (n)
    variable i, k : natural;
    variable b, c : bit;
    variable w : bit_vector(0 to 3);
    variable r : pair;
    variable m : pairs(0 to 7);
  begin
    i := 3;
    k := i + n;
    w := v;
    w(i) := a;
    w(i to i + 1) := v(1 downto 0);
    m(n).y(k) := b;
    m(2) := (x => b, y => "10");
    r := m(n);
    (b, c) := bit_vector'("01");
    (y => r.y, x => c) := m(k);
    w := (0 => a, 1 to 2 => '1', others => b);
    chosen : i := 1 when a = '1' else k when b = '1' else 7;
    i := 5 when a = '1';
    with n select
      c := '1' when 0 | 4 to 6, a when others;
  end process;
end architecture;
