-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic work.e.g : std.textio.text
-- CHECK-NEXT: t.vhd:47..51: error[DT0311]: a constant cannot be of file type text
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
entity e is
  generic (g : text);
end;
