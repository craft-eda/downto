-- An alias of a type declared in a process, a block or a generate nested in
-- the block makes the literals of an enumeration type and the units of a
-- physical type visible inside that region (LRM 6.6.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK: 342..345 col -> work.e(a).lp.col@alias
-- CHECK-NEXT: 349..352 red -> work.pa.red@literal
-- CHECK-NEXT: 366..367 v -> work.e(a).lp.v@variable
-- CHECK-NEXT: 371..376 green -> work.pa.green@literal
-- CHECK: 494..495 s -> work.e(a).s@signal
-- CHECK-NEXT: 499..504 green -> work.pa.green@literal
-- CHECK-NEXT: 510..511 d -> work.e(a).d@signal
-- CHECK-NEXT: 517..519 mm -> work.pb.mm@unit
-- CHECK-NEXT: 570..571 s -> work.e(a).s@signal
-- CHECK-NEXT: 575..578 red -> work.pa.red@literal
-- CHECK-NEXT: 586..587 d -> work.e(a).d@signal
-- CHECK-NEXT: 593..595 um -> work.pb.um@unit
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package pa is
  type color is (red, green);
end package;
package pb is
  type dist is range 0 to 1000
    units
      um;
      mm = 1000 um;
    end units;
end package;
entity e is
end entity;
architecture a of e is
  signal s : work.pa.color;
  signal d : work.pb.dist;
begin
  lp : process
    alias col is work.pa.color;
    variable v : col := red;
  begin
    v := green;
    wait;
  end process lp;
  blk : block
    alias col is work.pa.color;
    alias ds is work.pb.dist;
  begin
    s <= green;
    d <= 2 mm;
    g : for i in 0 to 1 generate
    begin
      s <= red;
      d <= 3 um;
    end generate g;
  end block blk;
end architecture;
