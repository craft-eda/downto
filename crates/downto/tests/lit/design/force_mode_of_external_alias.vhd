-- A force or release without a mode is of the driving value where its target is
-- a port of mode out, inout or buffer. An alias of an external name denotes the
-- object that name does, so its mode is that of the object, as with an alias of
-- a declared signal or of a port. One that is written is kept (DS-9, DS-12, LRM
-- 6.6.2, 8.7, 10.5.2.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.sub(a)
-- CHECK: unit 1: work.top(rtl)
-- CHECK-NOT: unknown
-- CHECK: port p : out type 0, unresolved at
-- CHECK-NEXT: port r : in type 0, unresolved at
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: signal t : type 0, unresolved at
-- CHECK-NEXT: signal v : type 2, unresolved at
-- CHECK-NEXT: global 0 :top:u:o : type 0, unresolved at
-- CHECK-NEXT: global 1 :top:u:io : type 0, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => t
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: global 0 <= force out '1'
-- CHECK-NEXT: global 1 <= release out
-- CHECK-NEXT: global 0 <= force out '0'
-- CHECK-NEXT: global 0 <= release out
-- CHECK-NEXT: v(1) <= force in '1'
-- CHECK-NEXT: global 0 <= force in '1'
-- CHECK-NEXT: global 1 <= release out
-- CHECK-NEXT: v(0) <= force in '1'
-- CHECK-NEXT: p <= force out '1'
-- CHECK-NEXT: r <= release in
-- CHECK-NEXT: wait
-- CHECK-NOT: unknown
-- CHECK-NOT: warning
-- FILE: t.vhd
entity sub is
  port (o : out bit; io : inout bit);
end entity;
architecture a of sub is
begin
end architecture;
entity top is
  port (p : out bit; r : in bit);
end entity;
architecture rtl of top is
  signal s, t : bit;
  signal v : bit_vector(0 to 1);
  alias outer is << signal .top.u.o : bit >>;
begin
  u : entity work.sub port map (s, t);
  process
    alias eo is << signal .top.u.o : bit >>;
    alias eio is << signal .top.u.io : bit >>;
    alias again is eo;
    alias part is << signal .top.v : bit_vector(0 to 1) >>(1);
    alias own is v(0);
    alias port_out is p;
    alias port_in is r;
  begin
    eo <= force '1';
    eio <= release;
    again <= force '0';
    outer <= release;
    part <= force '1';
    eo <= force in '1';
    eio <= release out;
    own <= force '1';
    port_out <= force '1';
    port_in <= release;
    wait;
  end process;
end architecture;
