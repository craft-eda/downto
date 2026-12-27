-- Each call names the callee that overload resolution chose, by the types of
-- its parameters or of its result (DS-10, DS-11, LRM 4.5, 12.5). An operator
-- the design declares is one too, written as an operator or as a call, and one
-- that an alias names (LRM 4.5.2, 6.6.3). Within its body the predefined
-- operator of another type stays an operation.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: pair = work.top(rtl).pair record (x : type 1; y : type 1)
-- CHECK-NEXT: type 3: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 4: work.top(rtl).pair record (x : type 1; y : type 1)
-- CHECK-NEXT: type 5: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 6: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 7: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved at
-- CHECK-NEXT: signal p : type 2, unresolved at
-- CHECK-NEXT: signal q : type 2, unresolved at
-- CHECK-NEXT: signal k : type 1, unresolved at
-- CHECK-NEXT: signal c : type 3, unresolved at
-- CHECK-NEXT: process in block 0: assignment on q, i, j at
-- CHECK-NEXT: p <= subprogram 1(subprogram 0(q, (i, j)), 3) : type 2
-- CHECK-NEXT: process in block 0: assignment on p at
-- CHECK-NEXT: q <= subprogram 0(subprogram 2(p), p) : type 2
-- CHECK-NEXT: process in block 0: assignment on a, i at
-- CHECK-NEXT: k <= subprogram 4(subprogram 3(a), i) : type 1
-- CHECK-NEXT: process in block 0: assignment on b, j at
-- CHECK-NEXT: c <= (subprogram 5(b) and subprogram 6(j)) : type 6
-- CHECK-NEXT: subprogram 0: function work.top(rtl)."+"[work.top(rtl).pair, work.top(rtl).pair return work.top(rtl).pair] return type 2 in block 0 at
-- CHECK-NEXT: parameter l : constant in type 2 at
-- CHECK-NEXT: parameter r : constant in type 2 at
-- CHECK-NEXT: return value ((l.x + r.x), (l.y + r.y)) : type 4
-- CHECK-NEXT: subprogram 1: function work.top(rtl)."+"[work.top(rtl).pair, std.standard.integer return work.top(rtl).pair] return type 2 in block 0 at
-- CHECK-NEXT: parameter l : constant in type 2 at
-- CHECK-NEXT: parameter r : constant in type 1 at
-- CHECK-NEXT: return value subprogram 0(l, type 2'((r, r))) : type 2
-- CHECK-NEXT: subprogram 2: function work.top(rtl)."-"[work.top(rtl).pair return work.top(rtl).pair] return type 2 in block 0 at
-- CHECK-NEXT: parameter l : constant in type 2 at
-- CHECK-NEXT: return value (.0 => (- l.x), .1 => (- l.y)) : type 4
-- CHECK-NEXT: subprogram 3: function work.top(rtl).make[std.standard.bit return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: return value type 0'pos(x) : type 5
-- CHECK-NEXT: subprogram 4: function work.top(rtl)."and"[std.standard.integer, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter l : constant in type 1 at
-- CHECK-NEXT: parameter r : constant in type 1 at
-- CHECK-NEXT: return value minimum(l, r) : type 5
-- CHECK-NEXT: subprogram 5: function work.top(rtl).make[std.standard.bit return std.standard.boolean] return type 3 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: return value (x = '1') : type 6
-- CHECK-NEXT: subprogram 6: function work.top(rtl).make[std.standard.integer return std.standard.boolean] return type 3 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: return value (x /= 0) : type 6
-- FILE: t.vhd
entity top is
  port (a, b : in bit; i, j : in integer);
end entity;
architecture rtl of top is
  type pair is record
    x, y : integer;
  end record;
  function "+"(l, r : pair) return pair is
  begin
    return (l.x + r.x, l.y + r.y);
  end function;
  function "+"(l : pair; r : integer) return pair is
  begin
    return l + pair'(r, r);
  end function;
  function "-"(l : pair) return pair is
  begin
    return (x => -l.x, y => -l.y);
  end function;
  function "and"(l, r : integer) return integer is
  begin
    return minimum(l, r);
  end function;
  function make(x : bit) return integer is
  begin
    return bit'pos(x);
  end function;
  function make(x : bit) return boolean is
  begin
    return x = '1';
  end function;
  function make(x : integer) return boolean is
  begin
    return x /= 0;
  end function;
  alias sum is "+" [pair, pair return pair];
  signal p, q : pair;
  signal k : integer;
  signal c : boolean;
begin
  p <= "+"(q, (i, j)) + 3;
  q <= sum(-p, p);
  k <= make(a) and i;
  c <= make(b) and make(j);
end architecture;
