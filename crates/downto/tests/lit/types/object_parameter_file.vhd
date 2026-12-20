-- A file parameter must be of a file type (LRM 4.2.2.4).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: procedure work.p.dump : [std.textio.text]
-- CHECK-NEXT: parameter work.p.dump.f : std.textio.text
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package p is
  procedure dump(file f : text);
end;
