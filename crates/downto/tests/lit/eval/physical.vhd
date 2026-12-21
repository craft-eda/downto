-- Physical literals take the largest integer not greater than the literal
-- times the unit's position (LRM 5.2.4.1), computed from the literal's
-- digits: 0.15 nm is 1 a, and 0.99999999999999999999 fs is 0 fs although
-- binary64 reads the literal as 1.0. Physical operators follow 9.2.7.
-- NVC 1.23.1 and GHDL 6.1.0 agree on every value except lit_floor and
-- lit_long, where both give one more than the text, and rem_t, which GHDL
-- rejects as an unhandled static function.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type work.p.distance = range 0 a to 10000000000000000 a
-- CHECK-NEXT:   unit work.p.a = 1 a
-- CHECK-NEXT:   unit work.p.nm = 10 a
-- CHECK-NEXT:   unit work.p.um = 10000 a
-- CHECK-NEXT:   constant work.p.lit_int = 3000000 fs
-- CHECK-NEXT:   constant work.p.lit_real = 1500000 fs
-- CHECK-NEXT:   constant work.p.lit_frac = 300000 fs
-- CHECK-NEXT:   constant work.p.lit_floor = 1 a
-- CHECK-NEXT:   constant work.p.lit_long = 0 fs
-- CHECK-NEXT:   constant work.p.lit_based = 5 a
-- CHECK-NEXT:   constant work.p.unit_only = 1000000 fs
-- CHECK-NEXT:   constant work.p.mul_int = 6000000 fs
-- CHECK-NEXT:   constant work.p.mul_real = 5000000 fs
-- CHECK-NEXT:   constant work.p.div_int = 3500000 fs
-- CHECK-NEXT:   constant work.p.ratio = 333
-- CHECK-NEXT:   constant work.p.mod_t = 200000 fs
-- CHECK-NEXT:   constant work.p.rem_t = -2000000 fs
-- CHECK-NEXT:   constant work.p.abs_t = 2000 fs
-- CHECK-NEXT:   constant work.p.pos_t = 2000
-- CHECK-NEXT:   constant work.p.val_t = 42 fs
-- CHECK-NEXT:   constant work.p.um_pos = 10000
-- CHECK-NEXT:   constant work.p.hi_t = 9223372036854775807 fs
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type distance is range 0 to 1e16
    units
      a;
      nm = 10 a;
      um = 1000 nm;
    end units;
  constant lit_int : time := 3 ns;
  constant lit_real : time := 1.5 ns;
  constant lit_frac : time := 0.3 ns;
  constant lit_floor : distance := 0.15 nm;
  constant lit_long : time := 0.99999999999999999999 fs;
  constant lit_based : distance := 16#0.8# nm;
  constant unit_only : time := ns;
  constant mul_int : time := 2 * 3 ns;
  constant mul_real : time := 2.5 ns * 2.0;
  constant div_int : time := 7 ns / 2;
  constant ratio : integer := 1 us / 3 ns;
  constant mod_t : time := (-1 ns) mod 300 ps;
  constant rem_t : time := (-5 ns) rem 3 ns;
  constant abs_t : time := abs (-2 ps);
  constant pos_t : integer := time'pos(2 ps);
  constant val_t : time := time'val(42);
  constant um_pos : integer := distance'pos(1 um);
  constant hi_t : time := time'high;
end package;
