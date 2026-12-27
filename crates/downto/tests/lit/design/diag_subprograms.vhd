-- An error in a subprogram makes unknown what has it, and the unknown cites it:
-- a missing body (DT0220), a return statement without the value of a function
-- or with one in a procedure (DT0339, LRM 10.13), or a name that is not
-- declared (DT0206). No warning is added (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: unknown 0: what the assignment does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 1: the body of subprogram none: error, DT0220 at t.vhd:{{[0-9.]+}}: function none has no body
-- CHECK-NEXT: unknown 2: what the statement does: error, DT0339 at t.vhd:{{[0-9.]+}}: a return statement in a function must have an expression (LRM 10.13)
-- CHECK-NEXT: unknown 3: what the statement does: error, DT0339 at t.vhd:{{[0-9.]+}}: a return statement in a procedure cannot have an expression (LRM 10.13)
-- CHECK-NEXT: unknown 4: the subtype of variable y: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 5: the initial value of variable z: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 6: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: signal a : type 0, unresolved at
-- CHECK-NEXT: signal b : type 0, unresolved at
-- CHECK-NEXT: signal c : type 0, unresolved at
-- CHECK-NEXT: signal d : type 0, unresolved at
-- CHECK-NEXT: signal e : type 0, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: a <= subprogram 0(i) : type 0
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: b <= subprogram 1(i) : type 0
-- CHECK-NEXT: process in block 0: call on c, i at
-- CHECK-NEXT: call subprogram 2(c, i)
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: d <= subprogram 3(i) : type 0
-- CHECK-NEXT: process in block 0: assignment on unknown 0 at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: subprogram 0: function work.p.none[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: subprogram 1: function work.top(rtl).no_value[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: if (x > 0) : type 2
-- CHECK-NEXT: unknown 2
-- CHECK-NEXT: return value x
-- CHECK-NEXT: subprogram 2: procedure work.top(rtl).with_value[std.standard.integer, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter o : signal out type 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: o <= x
-- CHECK-NEXT: unknown 3
-- CHECK-NEXT: subprogram 3: function work.top(rtl).wrong[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: variable y : unknown 4 at
-- CHECK-NEXT: variable z : type 0 = unknown 5 at
-- CHECK-NEXT: unknown 6
-- CHECK-NEXT: return value z
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0220]: function none has no body
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0339]: a return statement in a function must have an expression (LRM 10.13)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0339]: a return statement in a procedure cannot have an expression (LRM 10.13)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch is not declared
-- FILE: t.vhd
package p is
  function none(x : integer) return integer;
end package;
package body p is
end package body;
entity top is
  port (i : in integer);
end entity;
architecture rtl of top is
  function no_value(x : integer) return integer is
  begin
    if x > 0 then
      return;
    end if;
    return x;
  end function;
  procedure with_value(signal o : out integer; x : integer) is
  begin
    o <= x;
    return x;
  end procedure;
  function wrong(x : integer) return integer is
    variable y : nosuch;
    variable z : integer := missing;
  begin
    z := y + x;
    return z;
  end function;
  function bad_result(x : integer) return nosuch is
  begin
    return x;
  end function;
  signal a, b, c, d, e : integer;
begin
  a <= work.p.none(i);
  b <= no_value(i);
  with_value(c, i);
  d <= wrong(i);
  e <= bad_result(i);
end architecture;
