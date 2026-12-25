-- With --arch=last the root takes the last architecture in the order of the
-- files, as in elaboration (DS-2, LRM 7.3.3).
-- RUN: downto design --arch=last --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(second)
-- CHECK-NEXT: unit 0: work.top(second)
-- FILE: t.vhd
entity top is
end entity;
architecture first of top is
begin
end architecture;
architecture second of top is
begin
end architecture;
