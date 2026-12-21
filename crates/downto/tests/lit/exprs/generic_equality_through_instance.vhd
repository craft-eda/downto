-- The = and /= of a generic type seen through an instance are those of
-- its actual (LRM 6.5.3), so work.i1."=" takes integers, and the use
-- of i1 adds no second = for INTEGER. NVC 1.23.1 accepts it; GHDL 6.1.0
-- does not substitute the type and rejects the selected call.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 322..362 work.i1."="(1, 2) and work.i1."/="(3, 4) : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 322..339 work.i1."="(1, 2) : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 334..335 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 337..338 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 344..362 work.i1."/="(3, 4) : std.standard.boolean via implicit "/=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 357..358 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 360..361 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 390..391 5 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 419..424 k = 5 : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 419..420 k : std.standard.integer
-- CHECK-NEXT: 423..424 5 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t);
  function same(a, b : t) return boolean;
end package;
package body gp is
  function same(a, b : t) return boolean is
  begin
    return a = b;
  end function;
end package body;
package i1 is new work.gp generic map (t => integer);
use work.i1.all;
package u is
  constant b : boolean := work.i1."="(1, 2) and work.i1."/="(3, 4);
  constant k : integer := 5;
  constant e : boolean := k = 5;
end package;
