-- Members of an instance are typed by substitution (LRM 4.9, 6.5.3):
-- step takes and returns real in acc, whose "+" comes from the box
-- default and scale from twice (LRM 6.5.6.2); through the interface
-- package g of w, at_index has g8's index_t, a subtype of natural (LRM
-- 6.5.5). Both reference tools accept it.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 782..785 0.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 857..858 8 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 940..969 acc.step(acc.ZERO, 1.5) + 1.0 : std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 940..963 acc.step(acc.ZERO, 1.5) : std.standard.real via work.u.acc.step
-- CHECK-NEXT: 949..957 acc.ZERO : std.standard.real
-- CHECK-NEXT: 959..962 1.5 : std.standard.real (from universal_real)
-- CHECK-NEXT: 966..969 1.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 997..1012 (at_index => 3) : work.u.w.win_t
-- CHECK-NEXT: 998..1006 at_index : deferred (aggregate)
-- CHECK-NEXT: 1010..1011 3 : deferred (aggregate)
-- CHECK-NEXT: 1040..1054 s.at_index + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 1040..1050 s.at_index : std.standard.integer element at_index
-- CHECK-NEXT: 1040..1041 s : work.u.w.win_t
-- CHECK-NEXT: 1053..1054 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package acc_gpkg is
  generic (
    type sample_t;
    ZERO : sample_t;
    function "+"(l, r : sample_t) return sample_t is <>;
    function scale(s : sample_t) return sample_t
  );
  function step(a, b : sample_t) return sample_t;
end package;
package body acc_gpkg is
  function step(a, b : sample_t) return sample_t is
  begin
    return scale(a) + b;
  end function;
end package body;
package geom_gpkg is
  generic (N : positive);
  subtype index_t is natural range 0 to N - 1;
end package;
package win_gpkg is
  generic (package g is new work.geom_gpkg generic map (<>));
  type win_t is record
    at_index : g.index_t;
  end record;
end package;
package u is
  function twice(s : real) return real;
  package acc is new work.acc_gpkg generic map (sample_t => real, ZERO => 0.0, scale => twice);
  package g8 is new work.geom_gpkg generic map (N => 8);
  package w is new work.win_gpkg generic map (g => g8);
  constant c : real := acc.step(acc.ZERO, 1.5) + 1.0;
  constant s : w.win_t := (at_index => 3);
  constant k : integer := s.at_index + 1;
end package;
