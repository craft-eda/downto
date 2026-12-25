-- Each unit comes after those it instantiates, and instances whose generics,
-- port subtypes and bindings agree share one, through every level: 3 units of
-- leaf, 2 of mid (DS-2, LRM 14.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: generic w : type 0 = 1 at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: generic w : type 0 = 2 at
-- CHECK: unit 2: work.mid(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: generic w : type 0 = 1 at
-- CHECK-NEXT: instance a in block 0: unit 0 at
-- CHECK-NEXT: instance b in block 0: unit 1 at
-- CHECK: unit 3: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: generic w : type 0 = 3 at
-- CHECK: unit 4: work.mid(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: generic w : type 0 = 2 at
-- CHECK-NEXT: instance a in block 0: unit 1 at
-- CHECK-NEXT: instance b in block 0: unit 3 at
-- CHECK: unit 5: work.top(rtl)
-- CHECK: instance x in block 0: unit 2 at
-- CHECK-NEXT: instance y in block 0: unit 4 at
-- CHECK-NEXT: instance z in block 0: unit 2 at
-- FILE: t.vhd
entity leaf is
  generic (
    w : positive);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity mid is
  generic (
    w : positive);
end entity;
architecture rtl of mid is
begin
  a : entity work.leaf generic map (w);
  b : entity work.leaf generic map (w + 1);
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  x : entity work.mid generic map (1);
  y : entity work.mid generic map (2);
  z : entity work.mid generic map (1);
end architecture;
