-- Manager procedures drive single AXI4-Lite transfers through the
-- configured system and check data and response codes.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library axil_lib;
use axil_lib.axil_pkg.all;

entity axil_system_tb is
  generic (
    WAIT_STATES : natural := 1;
    BREADY_LAG  : natural := 0
  );
end entity axil_system_tb;

architecture sim of axil_system_tb is
  constant CLK_PERIOD : time := 8 ns;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal running : boolean := true;
  signal m_in    : m2s_t := M2S_IDLE;
  signal m_out   : s2m_t;
  signal errors  : natural;

  procedure write_word(signal   bus_out : inout m2s_t;
                       signal   bus_in  : in    s2m_t;
                       signal   clock   : in    std_ulogic;
                       constant addr    : in    addr_t;
                       constant data    : in    data_t;
                       variable resp    : out   resp_t;
                       constant strobe  : in    strb_t := "1111";
                       constant lag     : in    natural := 0) is
    variable aw_done, w_done : boolean := false;
  begin
    bus_out.awaddr  <= addr;
    bus_out.awvalid <= '1';
    bus_out.wdata   <= data;
    bus_out.wstrb   <= strobe;
    bus_out.wvalid  <= '1';
    handshake : loop
      wait until rising_edge(clock);
      if bus_in.awready = '1' then
        aw_done := true;
        bus_out.awvalid <= '0';
      end if;
      if bus_in.wready = '1' then
        w_done := true;
        bus_out.wvalid <= '0';
      end if;
      exit handshake when aw_done and w_done;
    end loop handshake;
    for i in 1 to lag loop
      wait until rising_edge(clock);
    end loop;
    bus_out.bready <= '1';
    wait until rising_edge(clock) and bus_in.bvalid = '1';
    resp := bus_in.bresp;
    bus_out.bready <= '0';
  end procedure write_word;

  procedure read_word(signal   bus_out : inout m2s_t;
                      signal   bus_in  : in    s2m_t;
                      signal   clock   : in    std_ulogic;
                      constant addr    : in    addr_t;
                      variable data    : out   data_t;
                      variable resp    : out   resp_t) is
  begin
    bus_out.araddr  <= addr;
    bus_out.arvalid <= '1';
    wait until rising_edge(clock) and bus_in.arready = '1';
    bus_out.arvalid <= '0';
    bus_out.rready  <= '1';
    wait until rising_edge(clock) and bus_in.rvalid = '1';
    data := bus_in.rdata;
    resp := bus_in.rresp;
    bus_out.rready <= '0';
  end procedure read_word;

  type access_kind_t is (WR, RD);
  type check_t is record
    kind   : access_kind_t;
    addr   : addr_t;
    data   : data_t;   -- written, or expected when read
    strobe : strb_t;
    resp   : resp_t;
  end record check_t;
  type check_list_t is array (positive range <>) of check_t;

  constant CHECKS : check_list_t := (
    (RD, x"4000_0004", x"0000_0101", "----", RESP_OKAY),
    (WR, x"4000_0004", x"1234_5678", "1111", RESP_OKAY),
    (RD, x"4000_0004", x"1234_5678", "----", RESP_OKAY),
    (WR, x"4000_0004", x"AABB_CCDD", "0101", RESP_OKAY),
    (RD, x"4000_0004", x"12BB_56DD", "----", RESP_OKAY),
    (WR, x"4000_100C", x"0F0F_0F0F", "1100", RESP_OKAY),
    (RD, x"4000_100C", x"0F0F_0203", "----", RESP_OKAY),
    (RD, x"4000_0000", x"0000_0100", "----", RESP_OKAY),
    (RD, x"5123_0008", x"CAFE_0032", "----", RESP_OKAY),
    (WR, x"5000_0000", x"FFFF_FFFF", "1111", RESP_SLVERR),
    (RD, x"5000_0000", x"CAFE_0030", "----", RESP_OKAY),
    (WR, x"6000_0000", x"FFFF_FFFF", "1111", RESP_DECERR),
    (RD, x"4000_2000", x"DEC0_DEAD", "----", RESP_DECERR),
    (RD, x"4000_1004", x"0000_0201", "----", RESP_OKAY)
  );
begin
  clk <= not clk after CLK_PERIOD / 2 when running;
  rst <= '1', '0' after 4 * CLK_PERIOD;

  dut : configuration work.axil_system_cfg
    generic map (WAIT_STATES => WAIT_STATES)
    port map (clk => clk, rst => rst, m_in => m_in, m_out => m_out, errors => errors);

  manager : process is
    variable data : data_t;
    variable resp : resp_t;
    variable item : check_t;
  begin
    wait until rst = '0';
    wait until rising_edge(clk);
    for i in CHECKS'range loop
      item := CHECKS(i);
      case item.kind is
        when WR =>
          write_word(m_in, m_out, clk, item.addr, item.data, resp,
                     strobe => item.strobe, lag => BREADY_LAG);
        when RD =>
          read_word(bus_out => m_in, bus_in => m_out, clock => clk,
                    addr => item.addr, data => data, resp => resp);
          assert data = item.data
            report "check " & integer'image(i) & ": read " & to_hstring(data) & " from "
                   & to_hstring(item.addr) & ", expected " & to_hstring(item.data)
            severity failure;
      end case;
      assert resp = item.resp
        report "check " & integer'image(i) & ": response " & resp_name(resp)
               & ", expected " & resp_name(item.resp)
        severity failure;
    end loop;
    wait until rising_edge(clk);
    assert errors = 2 report "interconnect counted " & integer'image(errors) & " errors"
      severity failure;
    report "axil_interconnect: PASS";
    running <= false;
    std.env.finish;
  end process manager;
end architecture sim;
