-- An access type is an entry with the subtype it designates, which can come
-- after it: the types of a list or a tree lead back to themselves and have one
-- entry each. A constraint is that of the designated subtype (DS-16, LRM 5.4.1,
-- 5.4.2). Those of a package instance are types of its own (LRM 4.9).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(sim)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: tree_ptr = work.types.tree_ptr access type 6
-- CHECK-NEXT: type 3: work.types.tree_list array (type 0 range 0 to 1) of type 2
-- CHECK-NEXT: type 4: forest = work.types.forest record (trees : type 3; parent : type 2)
-- CHECK-NEXT: type 5: forest_ptr = work.types.forest_ptr access type 4
-- CHECK-NEXT: type 6: tree = work.types.tree record (key : type 1; below : type 5)
-- CHECK-NEXT: type 7: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 8: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 7
-- CHECK-NEXT: type 9: ptr = work.types.ptr access type 8
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 0 range 7 downto 0) of type 7
-- CHECK-NEXT: type 11: byte_ptr = work.types.ptr access type 10
-- CHECK-NEXT: type 12: work.types.ptr access type 10
-- CHECK-NEXT: type 13: std.standard.integer range 0 to 9
-- CHECK-NEXT: type 14: digit_ptr = work.types.digit_ptr access type 13
-- CHECK-NEXT: type 15: std.standard.bit_vector array (type 0 range 3 downto 0) of type 7
-- CHECK-NEXT: type 16: work.types.table array (type 0 range 1 to 2) of type 15
-- CHECK-NEXT: type 17: work.types.table_ptr access type 16
-- CHECK-NEXT: type 18: std.standard.bit_vector array (type 0 range 1 to 3) of type 7
-- CHECK-NEXT: type 19: work.types.ptr access type 18
-- CHECK-NEXT: type 20: pointers = work.types.pointers record (first : type 19; second : type 11)
-- CHECK-NEXT: type 21: link = work.top(sim).numbers.link access type 22
-- CHECK-NEXT: type 22: node = work.top(sim).numbers.node record (value : type 1; word : type 15; rest : type 21)
-- CHECK-NEXT: type 23: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 24: std.standard.bit_vector array (type 0 range 1 downto 0) of type 7
-- CHECK-NEXT: type 25: link = work.top(sim).flags.link access type 26
-- CHECK-NEXT: type 26: node = work.top(sim).flags.node record (value : type 23; word : type 24; rest : type 25)
-- CHECK-NEXT: type 27: link_ptr = work.types.link_ptr access type 2
-- CHECK-NEXT: type 28: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 29: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 30: string = std.standard.string array (type 28 range <>) of type 29
-- CHECK-NEXT: type 31: line = std.textio.line access type 30
-- CHECK-NEXT: type 32: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 33: std.textio.side enumeration (right, left) range right to left
-- CHECK-NEXT: type 34: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 35: text = std.textio.text file of type 30
-- CHECK-NEXT: type 36: std.standard.string array (type 28 range 1 to 10) of type 29
-- CHECK-NEXT: type 37: std.standard.file_open_kind enumeration (read_mode, write_mode, append_mode) range read_mode to append_mode
-- CHECK-NEXT: type 38: side = std.textio.side enumeration (right, left) range right to left
-- CHECK-NEXT: type 39: width = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: constant bits of work.top(sim).numbers : type 0 = 4 at
-- CHECK-NEXT: constant bits of work.top(sim).flags : type 0 = 2 at
-- CHECK-NEXT: global 0 std.textio.output : type 35, open "STD_OUTPUT" (1 to 10) in write_mode at
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable t : type 2 at
-- CHECK-NEXT: variable f : type 5 at
-- CHECK-NEXT: variable p : type 9 at
-- CHECK-NEXT: variable b : type 11 at
-- CHECK-NEXT: variable c : type 12 at
-- CHECK-NEXT: variable d : type 14 at
-- CHECK-NEXT: variable w : type 17 at
-- CHECK-NEXT: variable r : type 20 = (first => null, second => null) at
-- CHECK-NEXT: variable n : type 21 at
-- CHECK-NEXT: variable m : type 25 at
-- CHECK-NEXT: variable to_link : type 27 at
-- CHECK-NEXT: variable l : type 31 at
-- CHECK-NEXT: call subprogram 0(l, 3, right, 0)
-- CHECK-NEXT: call subprogram 1(global 0, l)
-- CHECK-NEXT: wait
-- CHECK-NEXT: subprogram 0: procedure std.textio.write[std.textio.line, std.standard.integer, std.textio.side, std.standard.integer] at
-- CHECK-NEXT: parameter l : variable inout type 31 at
-- CHECK-NEXT: parameter value : constant in type 1 at
-- CHECK-NEXT: parameter justified : constant in type 38 at
-- CHECK-NEXT: parameter field : constant in type 39 at
-- CHECK-NEXT: foreign "downto:intrinsic std.textio.write [line, integer, side, width]"
-- CHECK-NEXT: subprogram 1: procedure std.textio.writeline[std.textio.text, std.textio.line] at
-- CHECK-NEXT: parameter f : file type 35 at
-- CHECK-NEXT: parameter l : variable inout type 31 at
-- CHECK-NEXT: foreign "downto:intrinsic std.textio.writeline [text, line]"
-- FILE: t.vhd
package lists is
  generic (type element; bits : natural);
  type node;
  type link is access node;
  type node is record
    value : element;
    word : bit_vector(bits - 1 downto 0);
    rest : link;
  end record;
end package;
package types is
  type tree;
  type forest;
  type tree_ptr is access tree;
  type forest_ptr is access forest;
  type tree_list is array (natural range <>) of tree_ptr;
  type tree is record
    key : integer;
    below : forest_ptr;
  end record;
  type forest is record
    trees : tree_list(0 to 1);
    parent : tree_ptr;
  end record;
  constant width : natural := 8;
  type ptr is access bit_vector;
  subtype byte_ptr is ptr(width - 1 downto 0);
  type digit_ptr is access integer range 0 to 9;
  type table is array (natural range <>) of bit_vector;
  type table_ptr is access table;
  type pointers is record
    first : ptr(1 to 3);
    second : byte_ptr;
  end record;
  type link_ptr is access tree_ptr;
end package;
use std.textio.all;
use work.types.all;
entity top is
end entity;
architecture sim of top is
  package numbers is new work.lists generic map (element => integer, bits => 4);
  package flags is new work.lists generic map (element => boolean, bits => 2);
begin
  process
    variable t : tree_ptr;
    variable f : forest_ptr;
    variable p : ptr;
    variable b : byte_ptr;
    variable c : ptr(7 downto 0);
    variable d : digit_ptr;
    variable w : table_ptr(1 to 2)(3 downto 0);
    variable r : pointers := (null, second => null);
    variable n : numbers.link;
    variable m : flags.link;
    variable to_link : link_ptr;
    variable l : line;
  begin
    write(l, 3);
    writeline(output, l);
    wait;
  end process;
end architecture;
