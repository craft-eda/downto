-- LIB=PATH places a file's units in that library; units sort by library and name.
-- RUN: downto hir lib=b.vhd a.vhd | FileCheck %s
-- CHECK: lib.b package b.vhd
-- CHECK-NEXT: work.a package a.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: b.vhd
package b is
end;
-- FILE: a.vhd
package a is
end;
