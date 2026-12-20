-- Register bank built from guarded blocks. Each register is a block whose
-- guard is the clock edge. Each read-bus line is a bus-kind signal driven
-- by one block per register, guarded by the read address, so that it falls
-- back to the resolution of no drivers when nothing is selected; a
-- register-kind line beside it holds the last value read.
library ieee;
use ieee.std_logic_1164.all;
use work.bus_pkg.all;

entity reg_bank is
  generic (COUNT : positive := 8);
  port (
    clk, rst  : in  std_ulogic;
    wr_en     : in  std_ulogic;
    waddr     : in  natural range 0 to COUNT - 1;
    wdata     : in  word_t;
    rd_en     : in  std_ulogic;
    raddr     : in  natural range 0 to COUNT - 1;
    events    : in  word_t;
    rdata     : out word_t;
    last_read : out word_t;
    irq       : out std_ulogic);
end entity reg_bank;

architecture blocks of reg_bank is
  signal regs    : word_array_t(0 to COUNT - 1);
  signal pending : boolean;
begin
  regs_gen : for i in 0 to COUNT - 1 generate
    constant DESC     : reg_desc_t := descriptor(i);
    signal write_here : boolean;
  begin
    write_here <= wr_en = '1' and waddr = i;

    storage : block (clk = '1' and not clk'stable) is
      generic (D : reg_desc_t);
      generic map (D => DESC);
      port (
        clr  : in  std_ulogic;
        we   : in  boolean;
        data : in  word_t;
        ev   : in  word_t;
        q    : out word_t);
      port map (clr => rst, we => write_here, data => wdata, ev => events, q => regs(i));
    begin
      kind_sel : case D.kind generate
        when plain : rw | ro =>
          q <= guarded D.reset when clr = '1' else
                       apply_write(D, q, data) when we else
                       unaffected;
        when sticky : w1c =>
          q <= guarded D.reset when clr = '1' else
                       apply_write(D, q, data) or (ev and D.mask) when we else
                       q or (ev and D.mask);
      end generate kind_sel;
    end block storage;
  end generate regs_gen;

  read_lines : for b in word_t'range generate
    -- Drivers start connected with the default value; '0' is neutral for
    -- the wired OR until the first guard evaluation disconnects them.
    signal line : wor_bit bus      := '0';
    signal hold : wor_bit register := '0';

    disconnect line : wor_bit after 0 ns;
    disconnect hold : wor_bit after 0 ns;
  begin
    sources : for i in 0 to COUNT - 1 generate
      selected : block (rd_en = '1' and raddr = i) is
        port (bit_in : in std_ulogic);
        port map (bit_in => regs(i)(b));
      begin
        line <= guarded bit_in;
        hold <= guarded bit_in;
      end block selected;
    end generate sources;

    rdata(b)     <= line;
    last_read(b) <= hold;
  end generate read_lines;

  any_pending : process (all) is
    variable p : boolean;
  begin
    p := false;
    for i in regs'range loop
      if descriptor(i).kind = w1c and regs(i) /= IDLE_WORD then
        p := true;
      end if;
    end loop;
    pending <= p;
  end process any_pending;

  irq_reg : block (clk = '1' and not clk'stable) is
  begin
    irq <= guarded '0' when rst = '1' else '1' when pending else '0';
  end block irq_reg;
end architecture blocks;
