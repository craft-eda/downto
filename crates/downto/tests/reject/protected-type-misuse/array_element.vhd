package channel_pkg is
  type dma_channel is protected
    procedure start(bytes : positive);
    procedure tick;
    impure function busy return boolean;
  end protected dma_channel;

  type channel_bank is array (0 to 3) of dma_channel;
end package channel_pkg;

package body channel_pkg is
  type dma_channel is protected body
    variable remaining : natural := 0;
    procedure start(bytes : positive) is
    begin
      remaining := bytes;
    end procedure;
    procedure tick is
    begin
      if remaining > 0 then
        remaining := remaining - 1;
      end if;
    end procedure;
    impure function busy return boolean is
    begin
      return remaining /= 0;
    end function;
  end protected body dma_channel;
end package body channel_pkg;
