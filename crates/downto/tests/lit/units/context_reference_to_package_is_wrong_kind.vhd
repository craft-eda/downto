-- A context reference must name a context declaration.
-- RUN: not downto units p.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: u.vhd:13..14: error[DT0204]: work.p is a package, expected a context declaration
-- FILE: p.vhd
package p is
end;
-- FILE: u.vhd
context work.p;
entity u is
end;
