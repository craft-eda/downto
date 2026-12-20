-- A cycle through an access type is the intended use of an incomplete
-- type and is accepted.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.node[1] : incomplete, completed by work.p.node[2]
-- CHECK-NEXT: type work.p.link : access work.p.node[1] (base work.p.node[2])
-- CHECK-NEXT: implicit "=" [work.p.link, work.p.link return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.link, work.p.link return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.link]
-- CHECK-NEXT: type work.p.node[2] : record (next_node)
-- CHECK-NEXT: implicit "=" [work.p.node[2], work.p.node[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.node[2], work.p.node[2] return std.standard.boolean]
-- CHECK-NEXT: field work.p.node[2].next_node : work.p.link
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type node;
  type link is access node;
  type node is record
    next_node : link;
  end record;
end;
