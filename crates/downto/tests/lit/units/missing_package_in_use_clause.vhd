-- A use clause naming an absent unit is diagnosed at the unit name.
-- RUN: not downto units u.vhd 2>&1 | FileCheck %s
-- CHECK: u.vhd:23..30: error[DT0202]: no design unit util.nothing
-- FILE: u.vhd
library util;
use util.nothing.all;
entity u is
end;
