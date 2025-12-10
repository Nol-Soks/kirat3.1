// SPDX-License-Identifier: Unlicense
pragma solidity ^0.8.30;

import "../lib/forge-std/src/Test.sol";
import "../src/Lock.sol";
contract TestContract is Test {
    BridgeETH bridge;
    USDT usdt;

    function setUp() public {
        usdt = new USDT();
        bridge = new BridgeETH(address(usdt)); 
    }

    function testNew() public {
        usdt.mint(0x0E41F18BF78E1bd7e31C091c9A02861faCe310E8,200);
        
    }
    
}
