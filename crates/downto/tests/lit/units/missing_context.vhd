-- A context reference to an absent unit is diagnosed.
-- RUN: not downto units u.vhd 2>&1 | FileCheck %s
-- CHECK: u.vhd:25..29: error[DT0202]: no design unit lib.none
-- FILE: u.vhd
library lib;
context lib.none;
entity u is
end;
