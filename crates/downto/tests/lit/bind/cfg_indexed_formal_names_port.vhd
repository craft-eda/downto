-- A formal designator may be an indexed name whose prefix is the formal port
-- (LRM 6.5.7.1); each prefix resolves to the component's port.
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 84..94 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 142..145 bit -> std.standard.bit@type
-- CHECK-NEXT: 159..163 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 174..175 o -> formal work.top(rtl).comp.o@port
-- CHECK-NEXT: 182..183 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 185..186 o -> formal work.top(rtl).comp.o@port
-- CHECK-NEXT: 193..194 t -> work.top(rtl).t@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  component comp is
    port (o : out bit_vector(1 downto 0));
  end component;
  signal s, t : bit;
begin
  u : comp port map (o(0) => s, o(1) => t);
end;
