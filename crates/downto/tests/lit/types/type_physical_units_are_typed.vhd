-- The primary and secondary units of a physical type are declarations of
-- that type (LRM 5.2.4.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: unit work.p.g : work.p.weight
-- CHECK: unit work.p.kg : work.p.weight
-- CHECK: unit work.p.t : work.p.weight
-- FILE: t.vhd
package p is
  type weight is range 0 to 1000000
    units
      g;
      kg = 1000 g;
      t = 1000 kg;
    end units;
end;
