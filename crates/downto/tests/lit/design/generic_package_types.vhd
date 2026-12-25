-- The generic types of a generic package are those of its actual, through
-- instances of packages nested in one another and design entities that
-- instantiate themselves (DS-3, LRM 6.5.5, 14.3.3.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: word_t = std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 3: state_t = work.top(rtl).state_t enumeration (idle, run) range idle to run
-- CHECK-NEXT: type 4: pair_t = work.leaf.p.pair_t record (word : type 2; item : type 3)
-- CHECK-NEXT: generic p : package is new work.pairs (w : package is work.top(rtl).w) at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: state_t = work.top(rtl).state_t enumeration (idle, run) range idle to run
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: word_t = std.standard.bit_vector array (type 2 range 2 downto 0) of type 3
-- CHECK-NEXT: type 5: pair_t = work.leaf.p.pair_t record (word : type 4; item : type 1)
-- CHECK-NEXT: generic p : package is new work.pairs (w : package is new work.words (width : type 0 = 3; item_t : type is type 1)) at
-- CHECK-NEXT: signal s : type 5, unresolved at
-- CHECK: unit 2: work.mid(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: state_t = work.top(rtl).state_t enumeration (idle, run) range idle to run
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: generic w : package is new work.words (width : type 0 = 3; item_t : type is type 1) at
-- CHECK-NEXT: generic depth : type 2 = 0 at
-- CHECK-NEXT: signal i : type 1, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 1 at
-- CHECK: unit 3: work.mid(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: state_t = work.top(rtl).state_t enumeration (idle, run) range idle to run
-- CHECK-NEXT: type 2: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: generic w : package is work.top(rtl).w at
-- CHECK-NEXT: generic depth : type 0 = 1 at
-- CHECK-NEXT: signal i : type 1, unresolved at
-- CHECK-NEXT: block 1 more in 0: alternative 0 at
-- CHECK-NEXT: constant width of work.mid(rtl).more.<alternative #0>.wider : type 2 = 3 at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- CHECK-NEXT: instance m in block 1: unit 2 at
-- CHECK: unit 4: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: constant width of work.top(rtl).w : type 0 = 2 at
-- CHECK-NEXT: instance m in block 0: unit 3 at
-- FILE: t.vhd
package words is
  generic (
    width : positive;
    type item_t);
  subtype word_t is bit_vector(width - 1 downto 0);
end package;
package pairs is
  generic (
    package w is new work.words generic map (<>));
  type pair_t is record
    word : w.word_t;
    item : w.item_t;
  end record;
end package;
entity leaf is
  generic (
    package p is new work.pairs generic map (<>));
end entity;
architecture rtl of leaf is
  signal s : p.pair_t;
begin
end architecture;
entity mid is
  generic (
    package w is new work.words generic map (<>);
    depth : natural);
end entity;
architecture rtl of mid is
  package p is new work.pairs generic map (w => w);
  signal i : w.item_t;
begin
  u : entity work.leaf generic map (p => p);
  more : if depth > 0 generate
    package wider is new work.words generic map (width => w.width + 1, item_t => w.item_t);
  begin
    m : entity work.mid generic map (w => wider, depth => depth - 1);
  end generate;
end architecture;
entity top is
end entity;
architecture rtl of top is
  type state_t is (idle, run);
  package w is new work.words generic map (width => 2, item_t => state_t);
begin
  m : entity work.mid generic map (w => w, depth => 1);
end architecture;
