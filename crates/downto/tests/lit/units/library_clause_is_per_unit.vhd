-- Context clauses belong to the following design unit only.
-- RUN: not downto units util=p.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: u.vhd:35..39: error[DT0200]: library util is not visible here
-- FILE: p.vhd
package p is
end;
-- FILE: u.vhd
library util;
entity a is
end;
use util.p.all;
entity b is
end;
