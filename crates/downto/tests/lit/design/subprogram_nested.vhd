-- A subprogram that a subprogram declares names the callee around it, whose
-- parameters and variables it reads and assigns, at each depth (DS-10, LRM 4.3,
-- 14.6). It can call the one around it again.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 4: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 5: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 6: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port n : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v, n at
-- CHECK-NEXT: o <= subprogram 3(v, n) : type 0
-- CHECK-NEXT: subprogram 0: impure function work.top(rtl).count[std.standard.bit_vector, std.standard.integer return std.standard.integer].walk[std.standard.integer return std.standard.integer].deeper[return std.standard.integer] return type 0 in subprogram 2 at
-- CHECK-NEXT: here := (here + 1) : type 3
-- CHECK-NEXT: return value subprogram 2(here) : type 0
-- CHECK-NEXT: subprogram 1: procedure work.top(rtl).count[std.standard.bit_vector, std.standard.integer return std.standard.integer].add[std.standard.bit] in subprogram 3 at
-- CHECK-NEXT: parameter b : constant in type 1 at
-- CHECK-NEXT: if ((b = '1') and (sum < limit)) : type 5
-- CHECK-NEXT: sum := (sum + 1) : type 3
-- CHECK-NEXT: subprogram 2: impure function work.top(rtl).count[std.standard.bit_vector, std.standard.integer return std.standard.integer].walk[std.standard.integer return std.standard.integer] return type 0 in subprogram 3 at
-- CHECK-NEXT: parameter at : constant in type 0 at
-- CHECK-NEXT: variable here : type 0 = at at
-- CHECK-NEXT: if (at = 4) : type 5
-- CHECK-NEXT: return value sum
-- CHECK-NEXT: call subprogram 1(x(at))
-- CHECK-NEXT: return value subprogram 0() : type 0
-- CHECK-NEXT: subprogram 3: function work.top(rtl).count[std.standard.bit_vector, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: parameter limit : constant in type 0 at
-- CHECK-NEXT: constant half : type 0 = 4 at
-- CHECK-NEXT: variable sum : type 0 = (limit mod 2) at
-- CHECK-NEXT: return value subprogram 2(0) : type 0
-- FILE: t.vhd
entity top is
  port (n : in natural; v : in bit_vector(7 downto 0); o : out natural);
end entity;
architecture rtl of top is
  function count(x : bit_vector; limit : natural) return natural is
    constant half : natural := x'length / 2;
    variable sum : natural := limit mod 2;
    procedure add(b : bit) is
    begin
      if b = '1' and sum < limit then
        sum := sum + 1;
      end if;
    end procedure;
    impure function walk(at : natural) return natural is
      variable here : natural := at;
      impure function deeper return natural is
      begin
        here := here + 1;
        return walk(here);
      end function;
    begin
      if at = half then
        return sum;
      end if;
      add(x(at));
      return deeper;
    end function;
  begin
    return walk(0);
  end function;
begin
  o <= count(v, n);
end architecture;
