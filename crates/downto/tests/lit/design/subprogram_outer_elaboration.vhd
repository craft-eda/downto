-- What a generic subprogram or package denotes is called as if by its own name
-- (DS-10, LRM 6.5.4, 6.5.5). Where a design entity instantiates itself, what
-- the generics of the inner one denote is of the outer one, whose constants
-- differ: it is not taken for what the inner one declares by the same name.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.chain(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: subprogram g: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram g is declared around an instance of the design entity, which is not followed (in work.chain(rtl))
-- CHECK-NEXT: unknown 1: subprogram next_of: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram next_of is declared around an instance of the design entity, which is not followed (in work.chain(rtl))
-- CHECK-NEXT: generic n : type 0 = 0 at
-- CHECK-NEXT: generic f : subprogram is work.chain(rtl).g[std.standard.integer return std.standard.integer] at
-- CHECK-NEXT: generic s : package is new work.steps (by : type 1 = 1) at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port o : out type 1, unresolved at
-- CHECK-NEXT: constant by of work.chain(rtl).own : type 1 = 0 at
-- CHECK-NEXT: signal a : type 1, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: a <= (((unknown 0(i) + subprogram 0(i)) + unknown 1(i)) + subprogram 1(i)) : type 2
-- CHECK-NEXT: subprogram 0: function work.chain(rtl).g[std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: return value (x + 0) : type 2
-- CHECK-NEXT: subprogram 1: function work.chain(rtl).own.next_of[std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: return value (x + 0) : type 2
-- CHECK: unit 1: work.chain(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 1 at
-- CHECK-NEXT: generic f : subprogram is work.plain.id[std.standard.integer return std.standard.integer] at
-- CHECK-NEXT: generic s : package is work.plain.one at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port o : out type 1, unresolved at
-- CHECK-NEXT: constant by of work.chain(rtl).own : type 1 = 1 at
-- CHECK-NEXT: signal a : type 1, unresolved at
-- CHECK-NEXT: block 1 more in 0: alternative 0 at
-- CHECK-NEXT: instance below in block 1: unit 0 at
-- CHECK-NEXT: port 0 => a
-- CHECK-NEXT: port 1 => o
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: a <= (((subprogram 0(i) + subprogram 1(i)) + subprogram 2(i)) + subprogram 3(i)) : type 2
-- CHECK-NEXT: subprogram 0: function work.plain.id[std.standard.integer return std.standard.integer] return type 1 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: return value x
-- CHECK-NEXT: subprogram 1: function work.chain(rtl).g[std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: return value (x + 1) : type 2
-- CHECK-NEXT: subprogram 2: function work.plain.one.next_of[std.standard.integer return std.standard.integer] return type 1 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: return value (x + 1) : type 2
-- CHECK-NEXT: subprogram 3: function work.chain(rtl).own.next_of[std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: return value (x + 1) : type 2
-- CHECK: unit 2: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: instance first in block 0: unit 1 at
-- CHECK-NEXT: port 0 => i
-- CHECK-NEXT: port 1 => o
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram g is declared around an instance of the design entity, which is not followed (in work.chain(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram next_of is declared around an instance of the design entity, which is not followed (in work.chain(rtl))
-- FILE: t.vhd
package steps is
  generic (by : integer);
  function next_of(x : integer) return integer;
end package;
package body steps is
  function next_of(x : integer) return integer is
  begin
    return x + by;
  end function;
end package body;
entity chain is
  generic (n : natural; function f(x : integer) return integer; package s is new work.steps generic map (<>));
  port (i : in integer; o : out integer);
end entity;
architecture rtl of chain is
  function g(x : integer) return integer is
  begin
    return x + n;
  end function;
  package own is new work.steps generic map (by => n);
  signal a : integer;
begin
  a <= f(i) + g(i) + s.next_of(i) + own.next_of(i);
  more : if n > 0 generate
    below : entity work.chain generic map (n => n - 1, f => g, s => own) port map (a, o);
  end generate;
end architecture;
package plain is
  function id(x : integer) return integer;
  package one is new work.steps generic map (by => 1);
end package;
package body plain is
  function id(x : integer) return integer is
  begin
    return x;
  end function;
end package body;
entity top is
  port (i : in integer; o : out integer);
end entity;
architecture rtl of top is
begin
  first : entity work.chain generic map (n => 1, f => work.plain.id, s => work.plain.one) port map (i, o);
end architecture;
