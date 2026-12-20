-- The same holds for STD, and references to the name then choose neither copy.
-- RUN: not downto units std=textio.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[DT0201]
-- CHECK: e.vhd:8..14: error[DT0203]: reference to ambiguous design unit std.textio
-- CHECK: textio.vhd:8..14: error[DT0201]: duplicate design unit std.textio
-- CHECK-NEXT: <std>/textio.vhd:{{[0-9]+}}..{{[0-9]+}}: note: also declared here (bundled)
-- FILE: textio.vhd
package textio is
end;
-- FILE: e.vhd
use std.textio.all;
entity e is
end;
