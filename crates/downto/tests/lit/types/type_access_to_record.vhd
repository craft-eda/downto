-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.node : record (value)
-- CHECK-NEXT: implicit "=" [work.p.node, work.p.node return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.node, work.p.node return std.standard.boolean]
-- CHECK-NEXT: field work.p.node.value : std.standard.integer
-- CHECK-NEXT: type work.p.node_ptr : access work.p.node
-- CHECK-NEXT: implicit "=" [work.p.node_ptr, work.p.node_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.node_ptr, work.p.node_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.node_ptr]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type node is record value : integer; end record;
  type node_ptr is access node;
end;
