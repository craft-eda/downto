-- A generic type seen through a package instance denotes the subtype
-- given as its actual (LRM 6.5.3, 4.9): INTEGER through ip2 and
-- BIT_VECTOR through ip3, so constraints, index subtypes, object aliases
-- and alias signatures are checked against the actual. Both reference
-- tools accept these uses.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT: generic-type work.gp.t : generic type
-- CHECK-NEXT: implicit "=" [work.gp.t, work.gp.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.gp.t, work.gp.t return std.standard.boolean]
-- CHECK-NEXT: generic work.gp.w : std.standard.positive (base std.standard.integer)
-- CHECK-NEXT: function work.gp.id : [work.gp.t return work.gp.t]
-- CHECK-NEXT: parameter work.gp.id.x : work.gp.t
-- CHECK-NEXT: work.gp package body t.vhd
-- CHECK-NEXT: function work.gp(body).id : [work.gp.t return work.gp.t]
-- CHECK-NEXT: parameter work.gp(body).id.x : work.gp.t
-- CHECK-NEXT: work.ip2 package instance t.vhd
-- CHECK-NEXT: work.ip3 package instance t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT: subtype work.u.sm : std.standard.integer range 0 to 3
-- CHECK-NEXT: type work.u.arr2 : array (std.standard.integer range <>) of std.standard.bit
-- CHECK-NEXT: implicit "=" [work.u.arr2, work.u.arr2 return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.u.arr2, work.u.arr2 return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.u.arr2, work.u.arr2 return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.u.arr2, work.u.arr2 return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.u.arr2, work.u.arr2 return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.u.arr2, work.u.arr2 return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "&" [work.u.arr2, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit "&" [std.standard.bit, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "&" [std.standard.bit, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit minimum [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit maximum [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit minimum [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit maximum [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "and" [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "or" [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "nand" [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "nor" [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "xor" [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "xnor" [work.u.arr2, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "and" [work.u.arr2, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit "or" [work.u.arr2, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit "nand" [work.u.arr2, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit "nor" [work.u.arr2, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit "xor" [work.u.arr2, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit "xnor" [work.u.arr2, std.standard.bit return work.u.arr2]
-- CHECK-NEXT: implicit "and" [std.standard.bit, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "or" [std.standard.bit, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "nand" [std.standard.bit, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "nor" [std.standard.bit, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "xor" [std.standard.bit, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "xnor" [std.standard.bit, work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "not" [work.u.arr2 return work.u.arr2]
-- CHECK-NEXT: implicit "and" [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "or" [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "nand" [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "nor" [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "xor" [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "xnor" [work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "sll" [work.u.arr2, std.standard.integer return work.u.arr2]
-- CHECK-NEXT: implicit "srl" [work.u.arr2, std.standard.integer return work.u.arr2]
-- CHECK-NEXT: implicit "sla" [work.u.arr2, std.standard.integer return work.u.arr2]
-- CHECK-NEXT: implicit "sra" [work.u.arr2, std.standard.integer return work.u.arr2]
-- CHECK-NEXT: implicit "rol" [work.u.arr2, std.standard.integer return work.u.arr2]
-- CHECK-NEXT: implicit "ror" [work.u.arr2, std.standard.integer return work.u.arr2]
-- CHECK-NEXT: implicit "?=" [work.u.arr2, work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit "?/=" [work.u.arr2, work.u.arr2 return std.standard.bit]
-- CHECK-NEXT: implicit to_string [work.u.arr2 return std.standard.string]
-- CHECK-NEXT: subtype work.u.bv4 : std.standard.bit_vector(0 to 3)
-- CHECK-NEXT: constant work.u.k : std.standard.integer
-- CHECK-NEXT: alias work.u.ka : object std.standard.integer
-- CHECK-NEXT: alias work.u.same : work.ip2.id [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: signal work.u.s : work.u.bv4 (base std.standard.bit_vector)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type T; W : positive);
  function id(x : T) return T;
end;
package body gp is
  function id(x : T) return T is begin return x; end function;
end;
package ip2 is new work.gp generic map (T => integer, W => 4);
package ip3 is new work.gp generic map (T => bit_vector, W => 4);
use work.ip2; use work.ip3;
package u is
  subtype sm is ip2.T range 0 to 3;
  type arr2 is array (ip2.T range <>) of bit;
  subtype bv4 is ip3.T(0 to 3);
  constant k : integer := 3;
  alias ka : ip2.T is k;
  alias same is ip2.id [integer return integer];
  signal s : bv4;
end;
