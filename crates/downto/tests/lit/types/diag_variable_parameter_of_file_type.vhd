-- A file type can only be the type of a file parameter (LRM 4.2.2.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: procedure work.p.dump : [std.textio.text]
-- CHECK-NEXT: parameter work.p.dump.f : std.textio.text
-- CHECK-NEXT: t.vhd:69..73: error[DT0311]: a variable cannot be of file type text
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package p is
  procedure dump(variable f : inout text);
end;
