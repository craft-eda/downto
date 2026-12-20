-- ISO 8859-1 letters fold case like ASCII letters.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: work.ärger entity
-- CHECK-NEXT: arch ölig
-- CHECK-NEXT: deps work.ärger
-- FILE: e.vhd
entity ÄRGER is
end;
architecture Ölig of ärger is
begin
end;
