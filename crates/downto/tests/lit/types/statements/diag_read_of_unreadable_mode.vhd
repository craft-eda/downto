-- A signal parameter of mode out cannot be read, nor a port of mode linkage
-- other than as the actual for a formal of mode linkage (LRM 6.5.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:188..192: error[DT0345]: line is a signal parameter of mode out, which cannot be read (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:411..412: error[DT0345]: o is a signal parameter of mode out, which cannot be read (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:500..504: error[DT0345]: vref is a port of mode linkage, which can be read only as the actual for a formal of mode linkage (LRM 6.5.2)
-- FILE: t.vhd
entity e is
  port (clk : in bit; vref : linkage bit; q : out bit);
end entity e;

architecture a of e is
  procedure pulse(signal line : out bit; signal level : in bit) is
  begin
    if line = '1' then
      line <= level;
    end if;
  end procedure;

  procedure copy(signal dst : out bit; src : bit) is
  begin
    dst <= src;
  end procedure;

  procedure relay(signal o : out bit) is
  begin
    copy(o, o);
  end procedure;
begin
  p : process (clk) is
    variable v : bit;
  begin
    v := vref;
    q <= v;
  end process p;
end architecture a;
