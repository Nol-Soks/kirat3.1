import { Mnemonic } from "ethers";
import express from "express";
import { MNEMONICS } from "./config.js";
import { HDNodeWallet } from "ethers";
const app = express();
app.use(express.json());
app.post('/signup', (req, res) => {
    // const username = req.body.username;
    // const passoword= req.body.passoword;
    const mnemonic = Mnemonic.fromPhrase(MNEMONICS);
    const seed = mnemonic.computeSeed();
    const hdNode = HDNodeWallet.fromPhrase(MNEMONICS);
    const hdNode2 = HDNodeWallet.fromMnemonic(mnemonic);
    const hdNode3 = HDNodeWallet.fromSeed(seed);
    const wallet = hdNode3.derivePath("m/44'/60'/0'/0/0");
    console.log(hdNode);
    console.log(hdNode2);
    console.log(hdNode3);
    console.log("PRIVATE KEY : ", wallet.privateKey);
    res.json({
        msg: "hi there"
    });
});
app.get('/depositaddress', (req, res) => {
    console.log("server is up");
    res.json({
        msg: "welcome"
    });
});
app.listen(3000);
//# sourceMappingURL=index.js.map