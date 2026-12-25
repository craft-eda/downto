-- The objects of packages declared in an architecture belong to the unit and
-- name their package, those of a package body and the generic constants of an
-- instance included (DS-5, LRM 4.7 to 4.9). An object of a library package
-- has one entry among the globals however often it is named (DS-5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 5 downto 0) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK: unit 2: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: word_t = std.standard.bit_vector array (type 1 range 5 downto 0) of type 2
-- CHECK-NEXT: type 4: word_t = std.standard.bit_vector array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: generic n : type 0 = 3 at
-- CHECK-NEXT: constant twice of work.top(rtl).own : type 0 = 6 at
-- CHECK-NEXT: constant later of work.top(rtl).own : type 0 = 8 at
-- CHECK-NEXT: constant hidden of work.top(rtl).own(body) : type 0 = 5 at
-- CHECK-NEXT: constant width of work.top(rtl).inst : type 0 = 6 at
-- CHECK-NEXT: constant zero of work.top(rtl).inst : type 3 = "000000" (5 downto 0) at
-- CHECK-NEXT: signal strobe of work.top(rtl).inst : type 3, unresolved at
-- CHECK-NEXT: signal s : type 3, unresolved = "000000" (5 downto 0) at
-- CHECK-NEXT: global 0 work.lib8.strobe : type 4, unresolved at
-- CHECK-NEXT: instance a in block 0: unit 0 at
-- CHECK-NEXT: port 0 => strobe
-- CHECK-NEXT: instance b in block 0: unit 1 at
-- CHECK-NEXT: port 0 => global 0
-- CHECK-NEXT: instance c in block 0: unit 0 at
-- CHECK-NEXT: port 0 => zero
-- FILE: t.vhd
package sized is
  generic (
    width : positive;
    type item_t);
  subtype word_t is bit_vector(width - 1 downto 0);
  constant zero : word_t := (others => '0');
  signal strobe : word_t;
end package;
package lib8 is new work.sized generic map (width => 8, item_t => bit);
entity leaf is
  port (
    d : in bit_vector);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
  generic (
    n : positive := 3);
end entity;
architecture rtl of top is
  package own is
    constant twice : positive := 2 * n;
    constant later : positive;
  end package;
  package body own is
    constant hidden : positive := 5;
    constant later : positive := hidden + n;
  end package body;
  package inst is new work.sized generic map (width => own.twice, item_t => bit);
  signal s : inst.word_t := inst.zero;
begin
  a : entity work.leaf port map (d => inst.strobe);
  b : entity work.leaf port map (d => work.lib8.strobe);
  c : entity work.leaf port map (d => inst.zero);
end architecture;
