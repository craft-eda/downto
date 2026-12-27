-- What is not lowered of subprograms is unknown, with the reason: the callee of
-- an instance of a generic subprogram, that of a method, that of a subprogram a
-- generic denotes that is declared around the instance, and what is done with
-- access values in a body (DS-12). The rest of the body is there.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: subprogram local: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram local is declared around an instance of the design entity, which is not followed (in work.leaf(rtl))
-- CHECK-NEXT: generic hook : subprogram is work.top(rtl).local[std.standard.integer return std.standard.integer] at
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= unknown 0(i) : type 0
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bank = work.store.bank protected
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: unknown 0: subprogram larger_integer: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram larger_integer is an instance of a generic subprogram, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the subtype of variable c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable c is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the subtype of parameter c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of parameter c is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 3: a part of a condition of the if statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a part of a condition of the if statement reads or makes an access value, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 4: subprogram put: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram put is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: shared variable b : type 1 at
-- CHECK-NEXT: signal q : type 0, unresolved at
-- CHECK-NEXT: instance below in block 0: unit 0 at
-- CHECK-NEXT: port 0 => i
-- CHECK-NEXT: port 1 => o
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: q <= unknown 0(i, 3) : type 0
-- CHECK-NEXT: process in block 0: process on list i at
-- CHECK-NEXT: variable c : unknown 1 at
-- CHECK-NEXT: call subprogram 0(c)
-- CHECK-NEXT: call subprogram 1(b, i)
-- CHECK-NEXT: subprogram 0: procedure work.store.drop[work.store.cell] at
-- CHECK-NEXT: parameter c : variable inout unknown 2 at
-- CHECK-NEXT: if (c /= unknown 3) : type 3
-- CHECK-NEXT: call deallocate(c)
-- CHECK-NEXT: subprogram 1: procedure work.store.fill[work.store.bank, std.standard.integer] at
-- CHECK-NEXT: parameter b : variable inout type 1 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: call b.unknown 4(x)
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of parameter c is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of a condition of the if statement reads or makes an access value, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram put is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram local is declared around an instance of the design entity, which is not followed (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram larger_integer is an instance of a generic subprogram, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable c is of an access type, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
package store is
  type cell is access integer;
  type bank is protected
    impure function get return integer;
    procedure put(x : integer);
  end protected;
  procedure drop(variable c : inout cell);
  procedure fill(variable b : inout bank; x : integer);
  function larger
    generic (type t; function "<"(a, b : t) return boolean is <>)
    parameter (a, b : t) return t;
end package;
package body store is
  type bank is protected body
    variable held : integer := 0;
    impure function get return integer is
    begin
      return held;
    end function;
    procedure put(x : integer) is
    begin
      held := x;
    end procedure;
  end protected body;
  procedure drop(variable c : inout cell) is
  begin
    if c /= null then
      deallocate(c);
    end if;
  end procedure;
  procedure fill(variable b : inout bank; x : integer) is
  begin
    b.put(x);
  end procedure;
  function larger
    generic (type t; function "<"(a, b : t) return boolean is <>)
    parameter (a, b : t) return t is
  begin
    if a < b then
      return b;
    end if;
    return a;
  end function;
end package body;
use work.store.all;
entity leaf is
  generic (function hook(x : integer) return integer);
  port (i : in integer; o : out integer);
end entity;
architecture rtl of leaf is
begin
  o <= hook(i);
end architecture;
use work.store.all;
entity top is
  port (i : in integer; o : out integer);
end entity;
architecture rtl of top is
  function larger_integer is new larger generic map (t => integer);
  function local(x : integer) return integer is
  begin
    return x + 1;
  end function;
  shared variable b : bank;
  signal q : integer;
begin
  q <= larger_integer(i, 3);
  process (i)
    variable c : cell;
  begin
    drop(c);
    fill(b, i);
  end process;
  below : entity work.leaf generic map (hook => local) port map (i, o);
end architecture;
