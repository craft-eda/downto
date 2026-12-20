-- Library and unit names fold to lower case on the command line and in source.
-- RUN: downto units UTIL=pkg.vhd top.vhd | FileCheck %s
-- CHECK: util.pkg package
-- CHECK: work.top entity
-- CHECK-NEXT: deps util.pkg
-- FILE: pkg.vhd
package Pkg is
end package;
-- FILE: top.vhd
library Util;
use UTIL.PKG.all;
entity Top is
end entity;
