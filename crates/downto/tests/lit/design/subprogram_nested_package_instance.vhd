-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 3 downto 1) of type 3
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 5 downto 1) of type 3
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).pj : type 1 = 5 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= (subprogram 2(i) + subprogram 5(i)) : type 2
-- CHECK-NEXT: subprogram 0: function work.pi(body).outer[std.standard.integer return std.standard.integer].nest[std.standard.integer return std.standard.integer].deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 1 at
-- CHECK-NEXT: parameter r : constant in type 0 at
-- CHECK-NEXT: return value ((r + 3) + 3) : type 2
-- CHECK-NEXT: subprogram 1: function work.pi(body).outer[std.standard.integer return std.standard.integer].nest[std.standard.integer return std.standard.integer] return type 0 in subprogram 2 at
-- CHECK-NEXT: parameter q : constant in type 0 at
-- CHECK-NEXT: variable v : type 4 at
-- CHECK-NEXT: return value (subprogram 0(q) + 3) : type 2
-- CHECK-NEXT: subprogram 2: function work.pi.outer[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: return value (subprogram 1(n) + 1) : type 2
-- CHECK-NEXT: subprogram 3: function work.top(rtl).pj(body).outer[std.standard.integer return std.standard.integer].nest[std.standard.integer return std.standard.integer].deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 4 at
-- CHECK-NEXT: parameter r : constant in type 0 at
-- CHECK-NEXT: return value ((r + 5) + 5) : type 2
-- CHECK-NEXT: subprogram 4: function work.top(rtl).pj(body).outer[std.standard.integer return std.standard.integer].nest[std.standard.integer return std.standard.integer] return type 0 in subprogram 5 at
-- CHECK-NEXT: parameter q : constant in type 0 at
-- CHECK-NEXT: variable v : type 5 at
-- CHECK-NEXT: return value (subprogram 3(q) + 5) : type 2
-- CHECK-NEXT: subprogram 5: function work.top(rtl).pj.outer[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: return value (subprogram 4(n) + 1) : type 2

-- FILE: t.vhd
package gp is
  generic (w : natural);
  function outer(n : integer) return integer;
end package;
package body gp is
  function outer(n : integer) return integer is
    function nest(q : integer) return integer is
      variable v : bit_vector(w downto 1);
      function deep(r : integer) return integer is begin return r + w + v'length; end;
    begin return deep(q) + w; end;
  begin return nest(n) + 1; end;
end package body;
package pi is new work.gp generic map (w => 3);
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package pj is new work.gp generic map (w => 5);
begin
  o <= work.pi.outer(i) + pj.outer(i);
end architecture;
