-- Signal assignment statements: the delay mechanism, the waveform elements,
-- a target that is an aggregate, and a value converted to the subtype of
-- the target (LRM 10.5.2). A conditional or selected assignment is the if
-- or case statement it is equivalent to, with the label of the assignment
-- (DS-9, LRM 10.5.3, 10.5.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list clk at
-- CHECK-NEXT: variable t : type 6 at
-- CHECK-NEXT: variable i : type 7 at
-- CHECK-NEXT: q <= a
-- CHECK-NEXT: q <= a after 1000000 fs, (not a) : type 9 after 3000000 fs
-- CHECK-NEXT: q <= transport a after t
-- CHECK-NEXT: q <= a after 4000000 fs
-- CHECK-NEXT: first: q <= reject 2000000 fs inertial b after 4000000 fs
-- CHECK-NEXT: w <= v as type 4
-- CHECK-NEXT: w(i) <= a
-- CHECK-NEXT: w(i to 3) <= v(3 downto i)
-- CHECK-NEXT: (q, r) <= v(1 downto 0) as type 12
-- CHECK-NEXT: (s, w(0), w(1 to 2)) <= v as type 4
-- CHECK-NEXT: n <= (n + 1) : type 10
-- CHECK-NEXT: cond: if (?? b) : type 14
-- CHECK-NEXT: q <= a
-- CHECK-NEXT: elsif (sel = "00" (0 to 1)) : type 14
-- CHECK-NEXT: q <= unaffected
-- CHECK-NEXT: else
-- CHECK-NEXT: q <= b after 1000000 fs
-- CHECK-NEXT: if (clk = '1') : type 14
-- CHECK-NEXT: r <= a
-- CHECK-NEXT: picked: case sel
-- CHECK-NEXT: when "00" (0 to 1) | "01" (0 to 1)
-- CHECK-NEXT: w(i) <= transport a
-- CHECK-NEXT: when "10" (0 to 1)
-- CHECK-NEXT: w(i) <= transport b after 2000000 fs
-- CHECK-NEXT: when others
-- CHECK-NEXT: w(i) <= transport unaffected
-- FILE: t.vhd
entity top is
  port (clk, a, b : in bit; v : in bit_vector(3 downto 0); sel : in bit_vector(1 downto 0));
end entity;
architecture rtl of top is
  signal q, r, s : bit;
  signal w : bit_vector(0 to 3);
  signal n : integer range 0 to 9;
begin
  p : process (clk)
    variable t : time;
    variable i : natural range 0 to 3;
  begin
    q <= a;
    q <= a after 1 ns, not a after 3 ns;
    q <= transport a after t;
    q <= inertial a after 4 ns;
    first : q <= reject 2 ns inertial b after 4 ns;
    w <= v;
    w(i) <= a;
    w(i to 3) <= v(3 downto i);
    (q, r) <= v(1 downto 0);
    (s, w(0), w(1 to 2)) <= v;
    n <= n + 1;
    cond : q <= a when b else unaffected when sel = "00" else b after 1 ns;
    r <= a when clk = '1';
    picked : with sel select
      w(i) <= transport a when "00" | "01", b after 2 ns when "10", unaffected when others;
  end process;
end architecture;
