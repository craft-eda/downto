-- A universal integer actual fits both a T and an INTEGER parameter, and
-- nothing else tells the calls apart (LRM 12.5); both reference tools
-- reject the call.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 58..65 0 to 10 : universal_integer range
-- CHECK-NEXT: 58..59 0 : universal_integer
-- CHECK-NEXT: 63..65 10 : universal_integer
-- CHECK-NEXT: 118..122 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 186..190 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 223..227 f(1) : error
-- CHECK-NEXT: 225..226 1 : universal_integer
-- CHECK-NEXT: t.vhd:223..227: error[DT0305]: ambiguous function f: 2 interpretations fit: work.e(a).f[1] [t return boolean]; work.e(a).f[2] [integer return boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type t is range 0 to 10;
  function f(x : t) return boolean is begin return true; end;
  function f(x : integer) return boolean is begin return true; end;
  constant c : boolean := f(1);
begin
end;
