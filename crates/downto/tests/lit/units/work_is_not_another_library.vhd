-- A unit in library util is not visible as work.pkg from library work.
-- RUN: not downto units util=pkg.vhd top.vhd 2>&1 | FileCheck %s
-- CHECK: work.top entity
-- CHECK-NOT: deps
-- CHECK: top.vhd:9..12: error[DT0202]: no design unit work.pkg
-- FILE: pkg.vhd
package pkg is
end package;
-- FILE: top.vhd
use work.pkg.all;
entity top is
end entity;
