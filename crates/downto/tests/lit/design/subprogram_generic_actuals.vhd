-- A call of a generic subprogram of the unit or of a block calls what that
-- denotes: a function of a package or of the unit, or a predefined operation
-- (DS-4, DS-10, DS-11, LRM 6.5.4, 11.2). The names and defaults of the
-- parameters are those of the generic (LRM 9.3.4, note 2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.sorter(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 2: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: generic element : type is type 0 at
-- CHECK-NEXT: generic less : subprogram is work.helpers.less_than[std.standard.integer, std.standard.integer, std.standard.boolean return std.standard.boolean] at
-- CHECK-NEXT: generic "=" : subprogram is predefined binary Eq of std.standard.integer at
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port lowest : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: if (subprogram 1(a, b, true) or (a = b)) : type 1
-- CHECK-NEXT: lowest <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: lowest <= b
-- CHECK-NEXT: subprogram 0: function work.helpers.smaller[std.standard.integer, std.standard.integer return std.standard.boolean] return type 2 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter y : constant in type 0 at
-- CHECK-NEXT: return value (x < y) : type 1
-- CHECK-NEXT: subprogram 1: function work.helpers.less_than[std.standard.integer, std.standard.integer, std.standard.boolean return std.standard.boolean] return type 2 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter y : constant in type 0 at
-- CHECK-NEXT: parameter strict : constant in type 2 at
-- CHECK-NEXT: return value (subprogram 0(x, y) or (not strict)) : type 1
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 2: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port j : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: port p : out type 0, unresolved at
-- CHECK-NEXT: block 1 inner in 0: block at
-- CHECK-NEXT: generic f : subprogram is work.top(rtl).before[std.standard.integer, std.standard.integer, std.standard.boolean return std.standard.boolean] at
-- CHECK-NEXT: instance sorted in block 0: unit 0 at
-- CHECK-NEXT: port 0 => i
-- CHECK-NEXT: port 1 => j
-- CHECK-NEXT: port 2 => o
-- CHECK-NEXT: process in block 1: assignment on i, j at
-- CHECK-NEXT: if subprogram 1(i, j, false) : type 2
-- CHECK-NEXT: p <= i
-- CHECK-NEXT: else
-- CHECK-NEXT: p <= j
-- CHECK-NEXT: subprogram 0: function work.helpers.smaller[std.standard.integer, std.standard.integer return std.standard.boolean] return type 2 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter y : constant in type 0 at
-- CHECK-NEXT: return value (x < y) : type 1
-- CHECK-NEXT: subprogram 1: function work.top(rtl).before[std.standard.integer, std.standard.integer, std.standard.boolean return std.standard.boolean] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter y : constant in type 0 at
-- CHECK-NEXT: parameter strict : constant in type 2 at
-- CHECK-NEXT: return value (subprogram 0(x, y) or ((x = y) and (not strict))) : type 1
-- FILE: t.vhd
package helpers is
  function smaller(x, y : integer) return boolean;
  function less_than(x, y : integer; strict : boolean) return boolean;
end package;
package body helpers is
  function smaller(x, y : integer) return boolean is
  begin
    return x < y;
  end function;
  function less_than(x, y : integer; strict : boolean) return boolean is
  begin
    return smaller(x, y) or not strict;
  end function;
end package body;
entity sorter is
  generic (
    type element;
    function less(left_one, right_one : element; strict : boolean := true) return boolean;
    function "="(a, b : element) return boolean is <>
  );
  port (a, b : in element; lowest : out element);
end entity;
architecture rtl of sorter is
begin
  lowest <= a when less(right_one => b, left_one => a) or a = b else b;
end architecture;
use work.helpers.all;
entity top is
  port (i, j : in integer; o, p : out integer);
end entity;
architecture rtl of top is
  function before(x, y : integer; strict : boolean) return boolean is
  begin
    return smaller(x, y) or (x = y and not strict);
  end function;
begin
  inner : block is
    generic (function f(x, y : integer; strict : boolean := false) return boolean);
    generic map (f => before);
  begin
    p <= i when f(i, j) else j;
  end block;
  sorted : entity work.sorter generic map (element => integer, less => less_than) port map (i, j, o);
end architecture;
