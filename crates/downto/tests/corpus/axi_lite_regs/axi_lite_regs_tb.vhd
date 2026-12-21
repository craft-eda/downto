library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;
library bus_lib;
use bus_lib.axi_lite_pkg.all;

entity axi_lite_regs_tb is
end entity axi_lite_regs_tb;

architecture sim of axi_lite_regs_tb is
  signal clk     : std_ulogic := '0';
  signal rst_n   : std_ulogic := '0';
  signal m2s     : axi_m2s_t := AXI_M2S_IDLE;
  signal s2m     : axi_s2m_t;
  signal irqs    : std_ulogic_vector(3 downto 0) := (others => '0');
  signal irq     : std_ulogic;
  signal control : data_t;
  signal scratch : data_t;
  signal done    : boolean := false;

  function to_unsigned(value, width : natural) return ieee.numeric_std.unsigned is
  begin
    return ieee.numeric_std.to_unsigned(value, width);
  end function;

  procedure write_reg(
    signal m : inout axi_m2s_t;
    signal s : in axi_s2m_t;
    signal c : in std_ulogic;
    addr : natural;
    data : data_t;
    resp : out resp_t;
    strb : strb_t := (others => '1')) is
  begin
    m.aw <= (addr => std_ulogic_vector(to_unsigned(addr, ADDR_WIDTH)), prot => "000", valid => '1');
    m.w  <= (data => data, strb => strb, valid => '1');
    m.bready <= '1';
    wait until rising_edge(c) and s.b.valid = '1';
    resp := s.b.resp;
    m.aw.valid <= '0';
    m.w.valid  <= '0';
    wait until rising_edge(c);
    m.bready <= '0';
  end procedure;

  procedure read_reg(
    signal m : inout axi_m2s_t;
    signal s : in axi_s2m_t;
    signal c : in std_ulogic;
    addr : natural;
    data : out data_t;
    resp : out resp_t) is
  begin
    m.ar <= (addr => std_ulogic_vector(to_unsigned(addr, ADDR_WIDTH)), prot => "000", valid => '1');
    m.rready <= '1';
    wait until rising_edge(c) and s.r.valid = '1';
    data := s.r.data;
    resp := s.r.resp;
    m.ar.valid <= '0';
    wait until rising_edge(c);
    m.rready <= '0';
  end procedure;

begin
  clk   <= not clk after 4 ns when not done;
  rst_n <= '1' after 20 ns;

  dut : entity work.axi_lite_regs
    generic map (VERSION => 16#0203#, NUM_IRQS => irqs'length)
    port map (clk, rst_n, m2s, s2m, irqs, irq, control => control, scratch => scratch);

  -- Expected values come from the register map in the specification of
  -- the block: identity D0E7 and the version, control resets to 1, the
  -- write-only scratch register to DEADBEEF, the interrupt mask to all ones.
  stimulus : process is
    variable value : data_t;
    variable resp  : resp_t;

    procedure expect_read(addr : natural; want : data_t; what : string) is
    begin
      read_reg(m2s, s2m, clk, addr, value, resp);
      assert resp = RESP_OKAY report what & ": read response " & to_string(resp) severity error;
      assert value = want
        report what & " read " & to_hstring(value) & ", expected " & to_hstring(want)
        severity error;
    end procedure;

    procedure expect_write(addr : natural; data : data_t; want : resp_t; what : string;
                           strb : strb_t := (others => '1')) is
    begin
      write_reg(m2s, s2m, clk, addr, data, resp, strb);
      assert resp = want
        report what & ": write response " & to_string(resp) & ", expected " & to_string(want)
        severity error;
    end procedure;

    procedure cycles(n : natural) is
    begin
      for i in 1 to n loop
        wait until rising_edge(clk);
      end loop;
    end procedure;
  begin
    wait until rst_n = '1';
    wait until rising_edge(clk);
    assert control = x"0000_0001" report "control reset value" severity error;
    assert scratch = x"DEAD_BEEF" report "scratch reset value" severity error;
    expect_read(16#000#, x"D0E7_0203", "identity");
    expect_read(16#004#, x"0000_0001", "control after reset");
    expect_read(16#010#, x"FFFF_FFFF", "irq_mask after reset");
    expect_read(16#008#, x"0000_0000", "status after reset");

    -- Byte strobes: only the two low lanes of the write-only register change.
    expect_write(16#100#, x"1234_5678", RESP_OKAY, "scratch", strb => "0011");
    assert scratch = x"DEAD_5678"
      report "scratch after strobed write " & to_hstring(scratch) severity error;
    expect_read(16#100#, x"0000_0000", "write-only scratch");

    expect_write(16#004#, x"0000_00A5", RESP_OKAY, "control");
    expect_read(16#004#, x"0000_00A5", "control readback");
    assert control = x"0000_00A5" report "control port" severity error;

    -- Writes to a read-only register are refused; unmapped addresses decode-error.
    expect_write(16#000#, x"0000_0000", RESP_SLVERR, "identity");
    expect_read(16#000#, x"D0E7_0203", "identity after refused write");
    expect_write(16#020#, x"FFFF_FFFF", RESP_DECERR, "unmapped");
    read_reg(m2s, s2m, clk, 16#020#, value, resp);
    assert resp = RESP_DECERR report "unmapped read response " & to_string(resp) severity error;

    -- An unmasked interrupt raises irq until it is cleared by writing one.
    irqs <= "0100";
    wait until rising_edge(clk);
    irqs <= "0000";
    wait until irq = '1' for 100 ns;
    assert irq = '1' report "unmasked interrupt not raised" severity error;
    -- The status register is a registered copy of the pending bits.
    cycles(2);
    expect_read(16#008#, x"0000_0004", "status with interrupt 2 pending");
    expect_write(16#00C#, (2 => '1', others => '0'), RESP_OKAY, "irq_pend");
    cycles(2);
    assert irq = '0' report "interrupt not cleared" severity error;
    expect_read(16#008#, x"0000_0000", "status after clear");

    -- A masked interrupt is pending but does not raise irq until unmasked.
    expect_write(16#010#, x"0000_0000", RESP_OKAY, "irq_mask");
    irqs <= "0010";
    wait until rising_edge(clk);
    irqs <= "0000";
    cycles(4);
    assert irq = '0' report "masked interrupt raised" severity error;
    expect_read(16#008#, x"0000_0002", "status with masked interrupt 1");
    expect_write(16#010#, x"0000_000F", RESP_OKAY, "irq_mask");
    cycles(2);
    assert irq = '1' report "unmasked pending interrupt not raised" severity error;
    expect_write(16#00C#, x"0000_000F", RESP_OKAY, "irq_pend");
    cycles(2);
    assert irq = '0' report "interrupt 1 not cleared" severity error;

    report "axi_lite_regs: PASS";
    done <= true;
    finish;
  end process stimulus;
end architecture sim;
