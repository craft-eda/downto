-- Diagnostics and their related sites come in the order of `downto eval`
-- of the project files under their paths and the other buffers under
-- their URIs: the sites of a duplicate unit by path, so those in project
-- files, /work/y.vhd before /work/z.vhd, precede those in buffers,
-- file:///work/a.vhd before file:///work/b.vhd.
-- RUN: downto serve session z.vhd y.vhd | FileCheck %s
-- CHECK: reply "init"
-- CHECK: publish a.vhd v1
-- CHECK-NEXT: 3:8-3:9 error DT0201 duplicate design unit work.p
-- CHECK-NEXT: note y.vhd 1:8-1:9 also declared here
-- CHECK-NEXT: note z.vhd 0:8-0:9 also declared here
-- CHECK-NEXT: note b.vhd 2:8-2:9 also declared here
-- CHECK-NEXT: publish b.vhd v1
-- CHECK-NEXT: 2:8-2:9 error DT0201 duplicate design unit work.p
-- CHECK-NEXT: note y.vhd 1:8-1:9 also declared here
-- CHECK-NEXT: note z.vhd 0:8-0:9 also declared here
-- CHECK-NEXT: note a.vhd 3:8-3:9 also declared here
-- CHECK-NEXT: publish y.vhd
-- CHECK-NEXT: 1:8-1:9 error DT0201 duplicate design unit work.p
-- CHECK-NEXT: note z.vhd 0:8-0:9 also declared here
-- CHECK-NEXT: note a.vhd 3:8-3:9 also declared here
-- CHECK-NEXT: note b.vhd 2:8-2:9 also declared here
-- CHECK-NEXT: publish z.vhd
-- CHECK-NEXT: 0:8-0:9 error DT0201 duplicate design unit work.p
-- CHECK-NEXT: note y.vhd 1:8-1:9 also declared here
-- CHECK-NEXT: note a.vhd 3:8-3:9 also declared here
-- CHECK-NEXT: note b.vhd 2:8-2:9 also declared here
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize {"capabilities":{"textDocument":{"publishDiagnostics":{"relatedInformation":true}}}}
open b.vhd
open a.vhd
-- FILE: z.vhd
package p is end;
-- FILE: y.vhd

package p is end;
-- FILE: b.vhd


package p is end;
-- FILE: a.vhd



package p is end;
