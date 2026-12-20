-- Duplicates are retained, compared ignoring case, and each copy is reported.
-- RUN: not downto units a.vhd b.vhd 2>&1 | FileCheck %s
-- CHECK: work.dup entity a.vhd:0..25
-- CHECK-NEXT: work.dup entity b.vhd:15..40
-- CHECK: a.vhd:7..10: error[DT0201]: duplicate design unit work.dup
-- CHECK-NEXT: b.vhd:22..25: note: also declared here
-- CHECK-NEXT: b.vhd:22..25: error[DT0201]: duplicate design unit work.dup
-- CHECK-NEXT: a.vhd:7..10: note: also declared here
-- FILE: a.vhd
entity dup is
end entity;
-- FILE: b.vhd
-- second copy
entity DUP is
end entity;
