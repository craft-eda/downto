-- Bus-functional Wishbone master procedures for testbenches.
library wb_lib;
context wb_lib.wb_ctx;

package wb_bfm_pkg is
  constant WB_TIMEOUT : time := 2 us;

  procedure wb_write(signal   clk   : in  std_ulogic;
                     signal   m2s   : out wb_m2s_t;
                     signal   s2m   : in  wb_s2m_t;
                     constant addr  : in  natural;
                     constant data  : in  word_t;
                     variable error : out boolean;
                     constant sel   : in  sel_t := "1111");

  procedure wb_read(signal   clk   : in  std_ulogic;
                    signal   m2s   : out wb_m2s_t;
                    signal   s2m   : in  wb_s2m_t;
                    constant addr  : in  natural;
                    variable data  : out word_t;
                    variable error : out boolean);
end package wb_bfm_pkg;

package body wb_bfm_pkg is
  procedure finish_cycle(signal   clk   : in  std_ulogic;
                         signal   m2s   : out wb_m2s_t;
                         signal   s2m   : in  wb_s2m_t;
                         variable error : out boolean) is
  begin
    wait until rising_edge(clk) and (s2m.ack = '1' or s2m.err = '1') for WB_TIMEOUT;
    assert s2m.ack = '1' or s2m.err = '1' report "Wishbone timeout" severity failure;
    error := s2m.err = '1';
    m2s <= WB_M2S_IDLE;
    -- Leave cyc low for a cycle so that the arbiter can switch masters.
    wait until rising_edge(clk);
  end procedure finish_cycle;

  procedure wb_write(signal   clk   : in  std_ulogic;
                     signal   m2s   : out wb_m2s_t;
                     signal   s2m   : in  wb_s2m_t;
                     constant addr  : in  natural;
                     constant data  : in  word_t;
                     variable error : out boolean;
                     constant sel   : in  sel_t := "1111") is
  begin
    m2s <= (cyc => '1', stb => '1', we => '1', adr => to_unsigned(addr, wb_addr_t'length),
            dat => data, sel => sel);
    finish_cycle(clk, m2s, s2m, error);
  end procedure wb_write;

  procedure wb_read(signal   clk   : in  std_ulogic;
                    signal   m2s   : out wb_m2s_t;
                    signal   s2m   : in  wb_s2m_t;
                    constant addr  : in  natural;
                    variable data  : out word_t;
                    variable error : out boolean) is
  begin
    m2s <= (cyc => '1', stb => '1', we => '0', adr => to_unsigned(addr, wb_addr_t'length),
            dat => (others => '0'), sel => "1111");
    wait until rising_edge(clk) and (s2m.ack = '1' or s2m.err = '1') for WB_TIMEOUT;
    data := s2m.dat;
    error := s2m.err = '1';
    m2s <= WB_M2S_IDLE;
    wait until rising_edge(clk);
  end procedure wb_read;
end package body wb_bfm_pkg;
