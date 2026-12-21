-- In a package whose header carries a generic clause together with a
-- generic map, a generic type denotes its actual (LRM 4.7, 6.5.3):
-- inner.z is a REAL, so it is no INTEGER. GHDL 6.1.0 agrees; NVC 1.23.1
-- keeps t a type of its own and also rejects the two lines before.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 76..80 real : deferred (association)
-- CHECK-NEXT: 105..108 1.5 : std.standard.real (from universal_real)
-- CHECK-NEXT: 148..161 inner.z + 1.0 : std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 148..155 inner.z : std.standard.real
-- CHECK-NEXT: 158..161 1.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 191..198 inner.z : error
-- CHECK-NEXT: t.vhd:191..198: error[DT0302]: expression of type real where type integer is required
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  package inner is
    generic (type t);
    generic map (t => real);
    constant z : t := 1.5;
  end package;
  constant m : real := inner.z + 1.0;
  constant bad : integer := inner.z;
end package;
