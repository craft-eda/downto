-- Wishbone classic RAM slave with byte selects and programmable wait
-- states. Addresses beyond DEPTH words end with an error.
library wb_lib;
context wb_lib.wb_ctx;

entity wb_ram is
  generic (
    DEPTH       : positive := 256;
    WAIT_STATES : natural  := 0
  );
  port (
    clk : in  std_ulogic;
    rst : in  std_ulogic;
    m2s : in  wb_m2s_t;
    s2m : out wb_s2m_t
  );
end entity wb_ram;

architecture rtl of wb_ram is
  type ram_t is array (0 to DEPTH - 1) of word_t;
  signal ram     : ram_t := (others => (others => '0'));
  signal waiting : natural range 0 to WAIT_STATES := 0;
  signal pending : boolean := false;
begin
  slave : process (clk) is
    variable index : natural;
  begin
    if rising_edge(clk) then
      s2m <= WB_S2M_IDLE;
      if rst = '1' then
        waiting <= 0;
        pending <= false;
      elsif m2s.cyc = '1' and m2s.stb = '1' and not pending then
        if waiting < WAIT_STATES then
          waiting <= waiting + 1;
        else
          waiting <= 0;
          pending <= true;
          index := to_integer(m2s.adr);
          if index >= DEPTH then
            s2m.err <= '1';
          elsif m2s.we = '1' then
            ram(index) <= merge(ram(index), m2s.dat, m2s.sel);
            s2m.ack <= '1';
          else
            s2m.dat <= ram(index);
            s2m.ack <= '1';
          end if;
        end if;
      else
        -- One idle cycle after each acknowledge ends the classic cycle.
        pending <= false;
      end if;
    end if;
  end process slave;
end architecture rtl;
