-- 'SUBTYPE and 'ELEMENT of an object denote its subtype and element subtype
-- with every index range, also those an actual or a value gives (LRM 5.3.2.2,
-- 16.2.2, 16.2.3), in each instance and for each value of a generate
-- parameter. For an alias it is the subtype of the alias.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK-NEXT: unit 0: work.leaf(rtl)
-- CHECK-NEXT: entity t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: architecture t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 0 to 2) of type 2
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 6 downto 5) of type 2
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 2 downto 0) of type 2
-- CHECK-NEXT: type 6: work.leaf(rtl).pi.words array (type 1 range 0 to 1) of type 5
-- CHECK-NEXT: type 7: std.standard.integer range 0 to 2
-- CHECK-NEXT: type 8: work.leaf(rtl).pair record (a : type 3; k : type 7)
-- CHECK-NEXT: type 9: work.leaf(rtl).pairs array (type 1 range 1 to 2) of type 8
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 1 range 2 to 3) of type 2
-- CHECK-NEXT: type 11: work.leaf(rtl).pair record (a : type 10; k : type 7)
-- CHECK-NEXT: type 12: work.leaf(rtl).pairs array (type 1 range 2 downto 1) of type 11
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 1 range 1 to 2) of type 2
-- CHECK-NEXT: generic n : type 0 = 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: generic g : type 3 = "101" (0 to 2) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port p : in type 4, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant w of work.leaf(rtl).pi : type 0 = 3 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal store of work.leaf(rtl).pi : type 6, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant c : type 9 = ((a => "101" (0 to 2), k => 0), (a => "101" (0 to 2), k => 0)) (1 to 2) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 12, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_port : type 4, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_generic : type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_value : type 8, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_element : type 11, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_part : type 10, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_number : type 7, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_alias : type 13, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_instance : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_bit : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- CHECK-NEXT: unit 1: work.leaf(rtl)
-- CHECK-NEXT: entity t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: architecture t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 0 to 0) of type 2
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 3 to 5) of type 2
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 4 downto 0) of type 2
-- CHECK-NEXT: type 6: work.leaf(rtl).pi.words array (type 1 range 0 to 1) of type 5
-- CHECK-NEXT: type 7: std.standard.integer range 0 to 4
-- CHECK-NEXT: type 8: work.leaf(rtl).pair record (a : type 3; k : type 7)
-- CHECK-NEXT: type 9: work.leaf(rtl).pairs array (type 1 range 1 to 2) of type 8
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 1 range 4 to 3) of type 2
-- CHECK-NEXT: type 11: work.leaf(rtl).pair record (a : type 10; k : type 7)
-- CHECK-NEXT: type 12: work.leaf(rtl).pairs array (type 1 range 4 downto 1) of type 11
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 1 range 1 to 3) of type 2
-- CHECK-NEXT: generic n : type 0 = 4 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: generic g : type 3 = "1" (0 to 0) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port p : in type 4, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant w of work.leaf(rtl).pi : type 0 = 5 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal store of work.leaf(rtl).pi : type 6, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant c : type 9 = ((a => "1" (0 to 0), k => 0), (a => "1" (0 to 0), k => 0)) (1 to 2) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 12, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_port : type 4, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_generic : type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_value : type 8, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_element : type 11, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_part : type 10, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_number : type 7, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_alias : type 13, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_instance : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_bit : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- CHECK-NEXT: unit 2: work.top(rtl)
-- CHECK-NEXT: entity t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: architecture t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 6 downto 5) of type 1
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range 3 to 5) of type 1
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 0 range 2 downto 0) of type 1
-- CHECK-NEXT: signal d : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal u : type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 each in 0: for generate, i : type 4 = 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal a : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 2 each in 0: for generate, i : type 4 = 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal a : type 6, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance l1 in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: instance l2 in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => u
-- CHECK-NEXT: process in block 1: process at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: variable v : type 5 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: wait
-- CHECK-NEXT: process in block 2: process at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: variable v : type 6 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: wait
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- FILE: t.vhd
package words_pkg is
  generic (w : positive);
  type words is array (natural range <>) of bit_vector(w - 1 downto 0);
  signal store : words(0 to 1);
end package;
entity leaf is
  generic (n : positive; g : bit_vector);
  port (p : in bit_vector);
end entity;
architecture rtl of leaf is
  package pi is new work.words_pkg generic map (w => n + 1);
  type pair is record a : bit_vector; k : natural range 0 to n; end record;
  type pairs is array (natural range <>) of pair;
  constant c : pairs := (1 to 2 => (a => g, k => 0));
  signal s : pairs(n downto 1)(a(n to 3));
  alias view : bit_vector(1 to p'length) is p;
  signal of_port : p'subtype;
  signal of_generic : g'subtype;
  signal of_value : c'element;
  signal of_element : s(1)'subtype;
  signal of_part : s(1).a'subtype;
  signal of_number : s(1).k'subtype;
  signal of_alias : view'subtype;
  signal of_instance : pi.store'element;
  signal of_bit : pi.store'element'element;
begin
end architecture;
entity top is end entity;
architecture rtl of top is
  signal d : bit_vector(6 downto 5);
  signal u : bit_vector(3 to 5);
begin
  l1 : entity work.leaf generic map (2, "101") port map (d);
  l2 : entity work.leaf generic map (4, "1") port map (u);
  each : for i in 1 to 2 generate
    signal a : bit_vector(i downto 0);
  begin
    process is
      variable v : a'subtype;
    begin
      wait;
    end process;
  end generate;
end architecture;
