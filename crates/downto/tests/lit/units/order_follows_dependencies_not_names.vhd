-- The analysis order puts dependencies first and breaks ties by name.
-- RUN: downto units z.vhd a.vhd | FileCheck %s
-- CHECK: order work.zz
-- CHECK-NEXT: order work.aa
-- FILE: z.vhd
package zz is
end;
-- FILE: a.vhd
use work.zz.all;
package aa is
end;
