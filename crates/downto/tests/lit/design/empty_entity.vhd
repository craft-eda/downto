-- A root without generics and ports is one unit with the places of its
-- entity and architecture (DS-2, LRM 14.2). Each part the tool does not emit
-- yet is listed with the requirement that describes it (DS-12).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 1
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK-NEXT: unit 0: work.top(rtl)
-- CHECK-NEXT:   entity t.vhd:7..10
-- CHECK-NEXT:   architecture t.vhd:39..42
-- CHECK-NEXT:   not yet emitted: port defaults (DS-4)
-- CHECK-NEXT:   not yet emitted: declared objects (DS-5)
-- CHECK-NEXT:   not yet emitted: nested blocks (DS-6)
-- CHECK-NEXT:   not yet emitted: instances (DS-7)
-- CHECK-NEXT:   not yet emitted: processes (DS-8)
-- CHECK-NEXT:   not yet emitted: subprograms (DS-10)
-- CHECK-NEXT:   not yet emitted: attributes (DS-5)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
end architecture;
