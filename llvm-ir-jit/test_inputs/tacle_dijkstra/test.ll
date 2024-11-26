; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct._QITEM = type { i32, i32, i32, ptr }
%struct._NODE = type { i32, i32 }

@dijkstra_checksum = dso_local global i32 0, align 4
@dijkstra_queueCount = dso_local global i32 0, align 4
@dijkstra_queueNext = dso_local global i32 0, align 4
@dijkstra_queueHead = dso_local global ptr null, align 8
@dijkstra_queueItems = dso_local global [1000 x %struct._QITEM] zeroinitializer, align 16
@dijkstra_rgnNodes = dso_local global [100 x %struct._NODE] zeroinitializer, align 16
@dijkstra_AdjMatrix = dso_local global [100 x [100 x i8]] [[100 x i8] c"  6\0C48\08\1E,^,'A\133[\01\05Y\22\19:\143&A\1E\07\14\0A3\12+Ga=\1A\059FA\00K\1DV]WW@KXYd\07(%&$,\18._+Y \05\0F:MH_\08&E%\18\1BZM\\\1F\1EP\1E%V!L\15MdD%\08\16EQ&^9", [100 x i8] c"L6A\0EYE\04\10\18/\07\15N5\11Q'2\16<]Y^\1Ea\10A+\14\18C>Nb*C .19<8,%K>\11\0D\0B((\04_d\009R\1F\00\018C\1Ed@HB?\12Q\13,\02?QN[@[\02FaI@a'\15NF\15.\196L\\T/9.\1F", [100 x i8] c"&\1FK(=\15T3V)\13\15%:VdaI,C<Z:\0D\1F1?,ILLMI\10Sd\04C38\07$M\0A_\1C\0A9\006\17<\090'(aET#,\19\0BS\08=S\0C\1Bd\22\00#\0A\0A`'W5\05(*B\0FZG7W'\05X1ad \04<QS5", [100 x i8] c"P\105\0E^\1DMc\10\1D\03\16G#\04=\06\19\0D\0B\1E\00\1B^B\19@\\\05/,U\1D?AY;)W)$9\1D\07\\!\22@;/L7\0D\020.\1B\0C%c\190S\14M\0D\09#7>L9\12H@\0A\04@J?M\0F\12[T $M\0A'K#W\17\16\1E%\1FA:", [100 x i8] c";\07\0ENO-6S\08^\0CV\09a*]_,F\05S\0A($\22>BG;a_\12\03\08>0\13\0Fb\1C\08\09PTH\15+BAOG\0DYN1\16\05\0E;A\0B51Q\1CM\1D/\\\1A)B\01\142I\07;\04H%LV\19\13\00\0E\18\0FI7]]\03IWPDd%", [100 x i8] c"^)\03=\1B\13!#N&I\0EP:\05c;\13\16(;N \11/G\03^'\02ac\09B<%U;&\1C?\0A\08\08#Q\06<d`B\18'@)4\22\0A\0B'P\08\04YJ@\\\19Y\1D\13\12\06\1C\1A\07\08!CJ_ c!`\053`S?#>G'\10\0AE\08#\17", [100 x i8] c"\037)L1DS\17C\0Fa=\0D=<K!MG\0F'H+LM;5\0B!X\22%\08LO\17\09>.L+\09\029F\1C\1FE\04DT\0A'\1A4R4\04]U;^\15!#C9,\1CEV%N6^\0E0\19S\12;!\1Cc\19Q.M3'>\09 1+!\0FdM\09", [100 x i8] c"D\1C/\0CR\06\1A`bK\0D9\07\087!7\00L\05\05\03\0F\035:$\22\17O\0A9\06\17E6\1D=1\1B$?T\09G\04\08\19GUaMX\0B.\06#S\07\18\1B\11R\22(\10XE,\03>. -7\021@^W\0EZ?DDKK\02\17R\1B3AKUG9&'\00", [100 x i8] c"\07\01.'\0CD)\1C\1F\00\0E-[+\0C:\115\1A)\00\13\\\1F<*\01\11.)T6\08a]\14@\00\0E=\00\1CH9G2QYF\07`F\1AW\01W_EF(\09\13^T\0FWG-WU\055\0D+\0A2^[&?b!c[VB+P#O\14\0AbP=\0DB\1F\18\12", [100 x i8] c"RaH='0\0Bc&1\1B\021\1A;\00:\01Q;PCFM.a8O\1BQ?KM\00$R0/Q5>\077Md\0DN\18Q\18S\1A[\12\02\02\0E\19/\07H\0AS\0E\0A\12`\19A*N]\10 F\0F\0B/\05:GYT\1BIV`XM+_0\13+>`=\18\14\\", [100 x i8] c"BbUR`\14@ICE\1E\03\17\0DaaB:2*\00,9V6UR\0E\08\01I)B\17\16=+V\00\09\15\1EO,,K(Lc8\11dC(3\14\19 \00d\00I(B`\1D]&Q]\0D\01Z\\.d 4K\1F\08:aKc\0D=Z.=Y\0C\22`N`\18$\22\04", [100 x i8] c"`\0DIUH\122F$\18C\0AR\1D3P+\0B#Y'\18\00IV,\22\09.\22P)04\\\13$)7'\1F\161\0D3C;^,_0SU0\15F:8-\04Z[\0B\03+FY-M,T\08BdXSB.ML\06\18;['.\1AaD%\00:\1CO\1B%0\10R\18", [100 x i8] c"<B \\A\13Ja \10H&)a`.+X*M\19\09\22\13X\1C8\01,\03\19FE\18\1Bd\09\00`\07T\22\0C[\1E\07$'_N\10V5\10G\06,\1A\076\1Ed\17A\172Ac\11\1AIC<U99\\]`4$N\04Z=K`\04D\03\19@E\0E\1C:\1F;80", [100 x i8] c"V\1CQ-\0C%\01F\1D@Y\1F)]\14\01CSI\004b@\14N]N\08\11d\16\02_\020\06'\0F+\22O\1FBW\17468\22]948WH\22O\0F*?\0FAA\09CORI_[\06'\15&\\\0A[.C[&Z+_LQ\1C\15?FTN\0005D^\00(X", [100 x i8] c"\\\0C]\0C\11U\17\07\1E8@\22-I\1CW\14\16\07S;[\1A;\05O\1AcO 4F\0B,S\1C_H\01[\1BA\19&\04\13\18\18\08cICYc\19<M\12\18\15\10*:\1B5\067/N8&GX\1D\08:0c08a\14Y4\12\0EN=c\020\0E,\05*a\0B?\0A7", [100 x i8] c"\130\19IMd\1E[cN\0D_b\01\0CRR[\08P]\16=\02\1C\02B\05AL=2ZV\16 44\162`\01\0A;FZ(3P\0Eb&%:(\1F<H\02[/?\07\02\0F\1D\22C0\17S\09\18;E^0\08\0B\1BZ\08\1F] &Z:\09\\0\1777\19$3<EA", [100 x i8] c"S3JIL*C\18\11,\11I\121A2W6\07>\0B\15U M\0AD^F$\1845b\18`\069VZC\02>U\11\1A\22F.) \17?\108\05\1A\17A>\1AYP-4G\06:\1B\\/==K-NC.\0E\0C5.$R\1C:W\15/\11SIH?U\18![0\1A", [100 x i8] c"1>5\09$c5\03\0ACR?OT-\07)b_YR+\1B5\05NM\04E\19b\115\10]YQ-:[\0C(6[ZA@\1F>:V+\01\0C?I[',\19\1E\07\08S\17\00&\04-`=\17\01\0EQ\\-,YJEJS$4-K\08U\12dQ\\\07\1ERJ\224V", [100 x i8] c"`\0C\08b^Y7&d+\0BDS_\03\00'N\09Z?\08%\14SC\018C5\07>B\10\19\19GP?FYK\03%#\06&J3/\1EP\15Cd\03dD\1ABW!\1B4\0F5+5c\06\16X/\1A\18Rc\1C\15\0FK3_?T=BS\1C:\0E\0E:*!'=L\\\19", [100 x i8] c"0\0EO_\06FL\04bbW'\0EQ\01c\07!Q\01\\`\10\0F\03\0F6\1E9\0C7\05]\00dcF*EC'\15\055\02\063L(cNb<<O?Kc;b\0AP\02\02PEC1\0A\02\101\17XD\\_VD\00T\0B@+G*H-(a*\11L\0BV8P\13\04Z", [100 x i8] c"XW\04MKHE#\17\02#\06Pc\0F2\065=.1E\1D\19P\0F/\19\223\0E\15&UbO9 \0D.\0005P\0C\22\1D\1268\1E\02\19<^\04)(\1EK:\0A>>`;(\12:5@\18CS\04O\11d?%8]'Q\12d3;\05Qd?:=\185W@%\0A", [100 x i8] c"SC\2212&\1B!\048F<\0FK\06!(9;.\04\18K>VdQ&\1D\110OT0\1BdW\15 9MD\10\\\09\16\\1O\10_S(F\0A\19#[\1D\1EJ+\08\18\\\02\17,\17\16\00B8\10:A\04\0F\0E1\1FK G\0A\08?-d\\*I\012a]\12W$)", [100 x i8] c"K$\07\1E\12\1F`\16\0CLG+2EP=N*H+\00\0D\0FD\1EO<0\1F>8\05b\1D\01R\1Aa\03&H(QYL\1A\0F5#W`\01CMEa\15\1C\0A\12Z \175=\19\22WX\03[\1A\09%QU@`\03cRAd0*D\0A\1D>X0\11\13%F/\1CFd\10", [100 x i8] c"I[\08R^Y!9T$\15\1F\01W.\09\148\04R\094c`8\22\08T\03\07B*@J\18:\1C\17Q\0B;\02\09\1A77\01LM\06\17W\18YRP\16Z\1E]?`\22\1B$\183\1E/b\08Id\11c\15H\00a0IV\22aJR+?%I7\00\227^$P\0AC]", [100 x i8] c"\07KAJ\\@_?\1E9M\02*\0BA\10;\07-a.B?Q\148SB 1;'Z\17\0CQ5I\091\1DW\11H@S6YZAU$\1E\0DS\10#ASC\0E\07IFaU3\10\18\1AA5OS[\08A\0Ab\14)0\16G>\046?$$\1E\10\09\02V\055$XM", [100 x i8] c"\1D5aJ\015S \1E.4G^)*\15->UQbQaISS,\01U -PU)64<\02TZ0\01=\07*E`6\1E.\00^\1A@ K.L*a\07W+:^a\096c;+\0C=F\13E\04\0E\16\00\1A\17<45\\]AD#=KXF!RB\08#\1E", [100 x i8] c"D,\08_Q\1C?U\084V#)\0B5^\03\0C:G\0DU\0B\007,RW\13STW\1B\\Q\07V\09:=\1B\09>D\15Q=\18]U=HFHI[\10\14M#\03\1AXa\12\22\03F\09\1B\1E%%\\\04\18I 0\1FS\08\034P*\08>>4?AN\10\1B>2\1E \1A", [100 x i8] c"\18>?\1B\14C3;AAZ0I]B\12\00K/?\1AL^\03;\15BK\11@\00)\19?D\0BaUF=1<\08X\12)\06\13\0F\130)=)\0A\13>*_.\05_5b:\15\08\14\05OQ\15\048\08YaQJ\0Bd\15\12=\1D_.9%(\02*\018\05;+\0EO\0E", [100 x i8] c";\19#\1DQ,T+\18:\14[-&\11Jd?\1F$\03!,G72`b\1E(\0C7A\0D2\0C9!70[*&$.7L-\11\06QW\06\199=)4\19%\\\03\\\17\10\07#J(8\15bb;d,PKYaR$26\1B\06\0ED\19\05\04S\08>\05\19E(AK", [100 x i8] c"?4H<\0AGF8\0C;4^_D\0D\15)^7Bd\190\0756cX<?>\16\0E\221[G\12.SMA*% 7\18'\0F-\04\0E$\13\15Y'WLc1\04X@\04$6K\14C\18@\1F \00\1D6\\EE$'S':F\1B?8F\1C\05J\0F#N\117\12%", [100 x i8] c"X\08\00U)D\0E_;1?=6\0BBOQ^)\03\1DEKE2\09.!\1E\1EG\12'%\02P\04S(\1Db\0294\0D\16\1E<RG\1D\0A\06\03O\16O[8L\15\1A^\1A?>H\22-\0B\1D*\0DV^]KZ\128\1B0!!\11N7?E\0A&8\02\1F0 ]\13 \03", [100 x i8] c"\1E=.+\0D\05\01X`V\09Yd*\15\11\14*P7\13\11\0AX\0E:\13\06M\11MIO\16\0F:^S-7D\14+D?\1E31'a\03:\0DP-\1B\03\1FdP0L4]@!2\18R=-\0FRY1\0AUd;\17`\1CQK\07]D\0AZ\228\03LJa\06I\0C\1E\14", [100 x i8] c"(K#X\1DU@\0E2\16%\0C\10UW\17M\15dB7\15#\1E_\1F\02!\0A 5\10J6FE&!S77WCGG\13<\0D(\19-=.P:\06N<'X]:F \0B'\00\10H2G]$%\1D\0687\13?P@\17\19+QbW)\02(d<\09\1F%\0Eb5V", [100 x i8] c"/Z,S\1AI71\1B(\0BIF\00@\0DR=BY\1D\06XY\0FU]\1ER\0BR`\01\1AN\1BAd*]'5\1F\096`Y\01\166Z4<+\06*\1BcHK\0A\13F\0B-\0E\04\0A\0D/E4Bd\1BV=\0F5T$*#`U)%N(K5\10_\16^\05$b\0F\0F", [100 x i8] c"\0A2\22M\10=\1CM+R<OZ_J)\02N\12\08\12G\18\0C<\11U>QBN\\\10\0B\22 &\1CKQ\09\01;B>d\06@+\18H=>>(\15O\181\1AZ\1ATH\03TF\08\0B-YX.\0E5JP;&YS\09\0F\0A&7\1FS-Q\08\01I\\I+K\0935", [100 x i8] c"6\05(BV;'\1F\11+\13B\13\01M9\16J'D\14\0E#<\05\07\02/\10\13B$[\05D+\1EJ(/S\1AO\01\1B\15\181`@SRN\11)1\\\09>J\1C\1BMVc,_\1CT\22)!<\14\22W);$\02YUU \02\19/^#\09C\1D\02+Q\016K`\03", [100 x i8] c"\09%$#\17%\16\1E>\18!2\08T0M\08_F\09F%\05I.VJd\1B#F\02H\05%_*\19\19\031\18\13\18\07C\00R\1CG\\bJ?FV\0E\094)-\15+S]/,#H#\04X;[\0B 9\0B\0D30G1X!U(0=\\7\05OA6G\0BbHS", [100 x i8] c" +F9!/Y8\19E\07I'8\1B'\06C5C\18J&\02&]I18\0BcY6\22\0BW0C*I#1\0B(G\04-NGb\0A_&1?L)$\\a/83\008?5\03\1D_L\1E,6FQ:R:`-E8ST\13;\18\15\10W\22H\04\00\1B!5\1F\1C", [100 x i8] c"/I:9\1A^&UK>PWa#EP\14\1B\03)+9KQ\1BK\08<\1B\05X)N\0BbGG\017\0C@\00c<\01C(\16=\09?F \043;O\19\12I\1EH\0D\071MNWOcc*A?DC`\0778TT]\0FX+K!\22;H@bU%\0C\1BRc\05", [100 x i8] c"P?\0D\0B\\0,X7c\09\040\01\14\02\0A=\01,VIJS\17\0B>2]\1A\16&Z\01\0F/1;\22G\17,K&\0B=(\16\15) \07\0D\068$T\114L,JPd*`.[\14Q\1B\0A[\020\01\1DXZ3_\16:\07_\0D\09N\1F=\13)\01A(+\1AVd/", [100 x i8] c" ^\17\16>G[[:P)\12DA\19>O\00\05L\1B\18S\1C8\16%RJ\03_\06a\11_\186U\0EN\1F8`c\14W\1BAW \06\0E\17Y\08-M\0C\1A3RX\17,G\11D\19ER\02d\03c@[U[\15&Z\1C4OS\1A\17<&1\0AV\02!\1DJ\10aA3", [100 x i8] c"-C\100\1FQ\04\10%\1A\14]\14&G\02@^>E\09H6\0BGT36P\0F\04\18SX'PD+>G#R@7\13\00:T_\13\12\03:HQ_7 \0E\01/\13\\`\06\1EL((%MK\13\06\1E&\076XDI\05GaN3:c1HBa9::?6!E<", [100 x i8] c"%\0C\018\12\1F<\\3\0E;Z\13\1DW?/\0A\1C`R^:'\11\10D&\0F\03@4\0FAJd>\00\\\0C\0E2\02!.7?;A[\14.2O3\22=\13HLY#_\03CDE\1CD<)RM+R\16b,/\1C\00CJ2\0B\\THM\15\0EA\17\08\22Z*\02T\0A", [100 x i8] c"?\18:\05!\05^a\0F(\18\0F\06A \128R8 FFa]N\1E0Wc\1Fa\1B\16\14 7]\194\07\1F*Z\04\06XY>#,<\04Q8?\184\0A\0A\11\08I,\1E^M3VDE;B\0B0FT\01:\0C%DH)0_GI\0C/S\1D78J3\0F\10\02C2", [100 x i8] c"G\\\0FR\063B\07K,,+\0F49\09\16`Y#O\11[\009\07RI\09\0EZQ\05\04\1C\0B\16<\13a\03\1D\05VQ?=E:1G\02C\1BEZ\222\1D,@\12[$YU/\0A- \07\0E>\0Cd\08)=,d\09\0ED*)%cKW\1BU\11-K5!\1AB\0AG", [100 x i8] c"cTU<>3D\03\0B\0BEW\\$` '^J]W:\09\1Fd\1C\1E\19^\06>\\Z\0C\114\1DV7(?Z^\15\\75\1F\0E]\17\00\11cb\10\1A\1B\07V\22#NZ\0D_)+.>1L3*a\09?\0F(M\08?+\19=(\075DQ&DRR9_+A%7", [100 x i8] c"]W\1E\0A_]\13:K;\00SX,J\0E2/C\11^G3K5KE`\05I\10b;\0D\07\13\05]+P\11,\1C\046D\12\03\0E3X\07\16\040)-\11\022Z\12\0E\0E\1FX!\03QM1bW,\02\06\0BWL]\04?B\1A\22\0E!Ob#\1D5\13+C3\1EB\14M", [100 x i8] c"\08EK=O+![`\091d&\0E\19H\1C:3\\;.,O7M`3\09\0F\1C\112E-\1D\0BNV\065\22I\\0b\1D+\16.\22/\\O\19\0C7W@@D:0\12];\0DF\02cL8 \0E\0D.\0C*Y\00Y\17\0D.\01\05;\16\\Y5<\0CC,\04\\9J^", [100 x i8] c"7\0F\0F5\1E\1Cc\08GXK;MX\04,]\1DB3\11U\0A`\116d\08MI\02\1FY\112U.0]S#C\07\0B6N\15\0D\07X@[&JW8^V@F\19 CP2\10@>\1E8\0A Y\11\09\08_\1F\15D\12U;\16\18\0BNTa*\13X(VCZD\1E\11c", [100 x i8] c"4\1B\1E(,\051\05$FI\14\15\1F+\0B*\14`\05\1C\0E]EC\1A\18\228\08cK#_\0E.\00\1D3$B\179W\15db\1DV;\00QJ<\0F(V'(\07/\05R1d?_B\\\0B\029\00\19\09\15[J\11L \11\16H+%N\1CM\12$ZZT&Y.c\15\04", [100 x i8] c"\09Z\1B\0A\0E\03b\04M\0E.Kc#/)H\18F0\08H\04b7*5D\07JH\10?c\1A+\01\18\0D,\04\19\13\02< \0A \16P.b\112_&;\0D\05BWM0\0F*):\09\1FG6#a'\048%\0EX;<\008M2\11QK\1EW\06T\1D7c%`9/\1A", [100 x i8] c"^C\1B8\05b\0C\08\0BBC%BZPS\06=\17\02/\1EV*33P.J\1A&C;\1F\17@\1D\01&\06!\04,d<Z0 2G\01?CW\05\11\033\1DMM!\0A#AdA<\00\02 !I*cd \0C\1F0Tc\0B2VS\227!? La\08M\1B\07\075J", [100 x i8] c"LUI\0E\1BH\0D;2\0BI!\09T2= T\10\1F\0C\0E\06\08Y1\01`86#\1F'\07. -;9`$\1D_.P\0AI\0B^Y\09IE\0F/9\1F1\12WE5\12J\1B\1E\05&7\1C!\\:_\03%\04L\0EA\1F\17%B\052\17$c)\16D=\06\07X\02\0D\\:", [100 x i8] c")\\\0FAV\12\018<SW9\05Z\17\0A(\0C\0C&\13#HP\07P!\0A;\19\22B\101\1FD!c\17;/\0A\105d\05\1D'\11*,\02+R1\10\1BR]VI\1A\127K1Y\07\0DO!=7\0FP\14\14K<\03SF\05\\\116\08-\02\00\1E)\1B\0E?D\1D3*+", [100 x i8] c"`KF2Z1G\09ZaOIB2@S\04H\1BI'\18P \04*d\22<)+7R\0C\05G\1B*.\10&\18Y\03)\134\0B9.T`$\1D\1B(H^(b\00S\12S_Z5X\1FBGE8;&a,9\07\01\029a\04W[\0A\18T3\15T!'B_`VR\1A", [100 x i8] c"34`IN!F\15ZMY:\00V\1CW*'\0A\198bKY\02\071b;b\18L\0FV0;\12\11QK=Ec=\14\1B\0D> Z5XW_*Y\01:5<7+\01F\1C1\1D\0C!L5<\0A4Wb-d\19+YOa)I\04`(>0B\10[C5UR0b\0E", [100 x i8] c"Z2JBD\1A?\0C\19Y7P!\11\14H\16S\0BT\1EMCX\09VH[!#HYV\0B65&\11 \1DH5LGG>*],\13L)>*\1CG\1BB\1B\1A\01c\0EW\0A#\05\0E4%+Z[\12<\1BQD\13\18W_\1F0\03;\12a\\\0BZ]\0AF-\14\04\10\22\16", [100 x i8] c"6+\0B\0A>%%\08\04\16c9S\1E\04V7Y1.\00&&MJ1aOBa\00V\05O>!\0FA)WW\06\09#\02\0E\159E$\03#(\07\0B\0D\17J\\7$](*%DK\12 SGUYQ\13[=\06\0D\1D\08\10A0[L>P\10\13\224NJ^\0E\07E!\05", [100 x i8] c"\11\038\05T)>,0K(8:GG\0E\0Cc^\1C\11\1BQ`CJLJ\08K-\19O\00a\1C):'7d-\0B\17\0F0%\1B.a8?Z$\188L\00`U)(\09\13\06\06\0E/\1E\13\02`@P\12-\1B\15H'\11^\01\06`]\1CH;Z8d`\1FV\01\03B\0F\00", [100 x i8] c"U\11`\0E?Q;Z\01a\1C\139`\\46W\17\0CL-OH+@'.\1D6\0CP%\08<dYU78/1K\03-!8c\13-N=[8c!V\04-Q::<` \13=WF\10*\10AT\14LS*)DW\12\1CM(^L\19bX\05\15\0B\1F\10+\10,\1DV", [100 x i8] c"<%\01\18\14XCE\1D\07$\10\19A;A\18\018\15Y=*d:\19\08JE\03\19_(\1AU\1BQ3`\09: \191?3PW4#J(>R\05\13I\0D;\07\10T\018M519\03-B\1C+:MH\089:<\\bB\14OG'4TA;d0\1B\15[PG/S", [100 x i8] c"RP\0A\18%6>-\0AVGDS$X\1B\06^O8:\047Hb*?M\0C\09\19<Y\022\\8\0B\02 aIdOKXI//\11\02\04\15\17*\12B\04=,QWG#Y\14\1B\0A `*_E)(\09_\0C\17)\1D\19\0B\11\0F6\01/\18?9\041\1B(\030!\0D.", [100 x i8] c"_7(\1D`.'9:>b65LGD\1DHQ5\22&\181A\1E4O\1D\1F\18\17V\1F50M\\\04\01\13D7H\09\\\06&?W:@\18RO8Nb\22\06\1C\19\1DQ\16R\1CA'cB: Wa*N\02.\077\03G.31\01\1C.\01\22)\1A\1E\150\0B1P\11", [100 x i8] c"\0D-K\0Bc%5L'BS_#\13(WE\07QQ\08R\15#\0B*1Y9_\05$(/\0E&T!P\17c\1DT\220ZW\10aC@G03H;<X0SR5V\15Bd\192 H'\1F\00\16A0N3\1F(T=\0A \0BS9GF\04\143\18\05'Z\04\1E\05$", [100 x i8] c"\01,!DB@\10\09Q\0D1AJ<a3*\13Y\0B\18\08\1C\0E\0DCFT@LVA\13\13d4S\0F=@_\0A_\22F9UNLI7B/SP<\10\10\09P\\`\0AM\0E\09\1C?[8]U W\12D+F-\13*BU80\1FR\1E/\\\09\04WWQC`L\1DW", [100 x i8] c"\1FY%?K\16aU\\)FdI\147\143%\11@\1C]DQO\0F/K[*\1BX\1E@\10H4\0C8+\13\19+\\-@N?\00_\1A_6=K LXI \1EBV\1Aa\01b0P\13\\c\0A\0088@!UA_M;0\03\00.-X\13MT3>\0A/\1DJ`\08", [100 x i8] c"^5I\035\1C\19\10>L/\165IF\16I\0FD<\00\0A,4I6AD^<M5O\0F\17\1F,0\0EH[\1B^\09d\1D\1FH,c \0B\09L\1D0`^\0F7\14:\08c(\1FaT-M7#\03\0E,\03+*KW(I@\0F\0E]\1DL5\0B\1FIE'%\08Fd:Q", [100 x i8] c"LO\10P]\1A1#D\17YK?\128M\0BV5\1EaT\02\1FY\05\06\18\05@\04/+W\1A\01\0D)\03/A\\X^\09,FW\1DY\10\19HU8\1A9>2>]7\08\01\07\01\02\14*\05\22I?\15B'\1F\02\19<[\083\1D;J7\0F\01\05M^\1A4_!\13@\14\1B", [100 x i8] c"#6\00c) %I\22\1Cc\\\022\14>\17KM\18.\14UH&-H9K\\T\0A\0B2K\12SN[SH8JKH<$_\01OU/c#\13$/[;\150+\1F;;HM\071\22[\158\1E`\1B9bX:L&\04)JZ+\14.\02\07^\0B'\12FM>N\1A", [100 x i8] c">\22/\11\1E\08\0AWHb,/\01\0F6K\04b=\11dE\0A\0AJ`.2\17\17*U\177D6\1D,(\00)3\0E*BDT$\1F\0A5\1E-\1E\06U\195\01\0E*+ABA V^*\19_S*\08[J*(\0AJ3?F>;M/2`0@\039\1C#\15\1A\14\0FD", [100 x i8] c"\0C\09\106TJ\1C\\\0D\04A\1E!\01]]N\05*'5I*\09\00Nb^b\0C=LX,\1E%\11\18\1Ca\1C<\1B=\1BV5\04[>\09\09\22\11U\00=R^\19<\15\00\0DA\1E206-,0G%\09bY>D-\17+6\17<\05\18\15W\11\0C\0D\04\0C\1AE\09+S\1D", [100 x i8] c"X^N\18\1EW\15V\0E7\1E\04b3\1B98\11,\08#8\15'E\0EK,9\17I\0A\102\22\0D\027c\11\09_\15\06-\0E\1D\00 J\09!`a&\1E\0AOJ!\02/+U?MbBb>SI9F-D2KER\0E,Q\09\06\13(T@P\10B\1A<3Z$\0E7\22", [100 x i8] c"+\03IdI\12CY]\01%\06\0B\11RU\02XDCD2c<\09\0F1\0C\1EF\0CIIU&\0B\02GC_'\03C\10\14\0F\00ZE\22\16$U\14?^$\0BH 0TGWEKA%\0B\1Fc2\22\1F!\14.dL\0F\22b\11\12\12PN\14:\10\12Hd7:\22`YH\06", [100 x i8] c"V$\17VC8\06P\150=7.N'\1E\18T20d\22\13AY+dT %8\11IO\03\05\00LU\16\17-+#\17SA\0D \0E=\1F\0E.`\02Y=4W@\08\04\025J\086\0F]*&\04U(^C\04\06cV!`dO:E!U\14\141_[\11\0E@\19DO", [100 x i8] c"ULSY<\16R^\1B6:OW6N\1FN\0C@>dT\0A^J\1C\07%\13)RF\10\1F:+\13\05$\0C;^[\0B\0DE*[Q\065PZ\1D(\1E\17\0D!\09\15\0FO\03\0C%.\1F\080,\22*\22-\15E6\0C\10<A`\0F<\01-TR-]\02<G\05&J\12E1", [100 x i8] c"B\0CSJ/^`\0F/J\1F\06\04^Y@=d\0D*,H,F\09\10\07S\22MbB7P(\01J\01T\14)Q^-(0\08\01/Y+:<6\1BE$\01\12F,\0F\01c`\07\00#K2\15\0F\1E\0E<%>#&L\17/!1C<\12\02\1B\02&G\11\06FO\0D$PY", [100 x i8] c"V\01\03R\0F\1E\12,\1F\16\136$4EEN5H\057L*IR\0B\11>/b2cc\13QP\0FA\17.6\08B8<#\18\04X>L+&\11RV\1DA/*>?)\1A1X\06@\12`\0AH\04*^@M\12\22\1FP\09(T\1B\15F\16VS@\0E.\04(=\\.\18\0A", [100 x i8] c"*\000\0C\09*LV\1AMS\05V\168O+\\\00`(AL4#\0F\0C^\1C\03\03$\03\110O\19ZA3B/\17\12$OaO$b(L\1C\0F\1C?b(8\19+\19\1B\0D\09K\\\22\1E\16Va$KQH\13M\107(\17aD\04\18\1F\01\1F5](O\13\13X<NX[", [100 x i8] c"B'5\01\0D!' L\165\10\0B\10T\0F(Q\11%\22L,O`? \15\06V\0BI\19\1E(\04\1D.\03\05D8\15OHG<O\12MR45\19a\0E7_#=P\0D!\04\09J\09'\13\0C\0A5\22bbID9\114\00c\03\13\18BdO<\22'(\0D',\17O\13\1C@", [100 x i8] c"b&\10 #PGE$X\15\02V[\15L9W\14S\15\1A\16\00A!Z\09\12\11I\1077\0E8\22U\\$&O\05Z#]B:PV)CN\1DC\08>9\11/JZ?`,+\11,\1BK/A5467\0AV\0CZ&58\0F1\17\18M.)\17\13bVQ\07_A\12\15", [100 x i8] c"'\1F4;1I\0D;\18\191>-\04,<^\22$')<\19\04\0BH\0C\06$a^L\1B\0C\22LU\0D\22K\04S\0316/\08//\0B5XG,;0\0FG64C\0E\1B^\1A\1BEM\06E3\0A46\1AHC\00UP\0B%\220Q]aa\1D\10\0E`\1E\0778\22Zc\06", [100 x i8] c":2\10LF\08/\03\09 1WES#\10KbO\03\0D]A,dVBdKA\05!QXK\10a\16VH6#:Y\11;G;81\1CF)<P(-\0B\05\14*\0A\13\16c^\05=R[ \01\19Z9\091\1B\22G+>(2\15V[!b>5'I&\1C%b!bP", [100 x i8] c"Z\1D/RU\039db[G(\12MZ\06?.'\1A\08:\1F/`;T;:/&0L4`\1A74\1A4*?:\1A\050 D<%<D_\\\0E8\10@\0FK\0A\13Y4GTO\1A\01G,+d\02#\04\10D'L\04c\0Ad8[\15I7$\0D\1F8\01T]3\1CU4", [100 x i8] c"A\1D=@b`D\0D\1DI7\22&Ad^8W M\17-\07-\0C[%\1DU\16/1\11J\0C\0EF/^AV0c\17\0D@T#3\0F\0B(\1B\123\05LX\01\1AL0L;\166I:C \165QXL<\11\19_\22\07\05(\22Z[\05\1F-\06:\14\15!P\095\12C\14", [100 x i8] c"37I\1F*\0E9\1A(3<\0D\16\00/N[\12\09\01\\!\16O DXUV\14G\02K+dT\188\09\1E\06#+_\018I;(0<\1FQR\09\0C\0Fa?\01S\22F:+F)C\19\10?c\11\05]\13\1B\1FNDO%c;VK%\00%CD\14\00&N+\07UMc", [100 x i8] c"C'aT\0BZ\02&\14.\05d2G\18#-\1C\01R_$D=(\0BF/>.\0B\1C4\08O?bQCT^'1+\09(N\14D-D\1CQ$Y\14/:!\09G-%\165R3\10\1DTd\16\16\0FAb7\08\11\16\13V\10\00\15\04W\22\1C\14+c\1F/W2\1C\03B9", [100 x i8] c"X\1F-L.\09J\00T[Y\03*\04\03?\088b\03L\06\01I57\160:6G\0BV\10Xb\\=cL\115O<:0Y \034#.;\03\12N\18\07\\0=?<\0CO/\0AFJK\0B[\1BZ\103\03\05TJ9U\13\0F6\03<,\0A3]&\0D42:A<\1C&", [100 x i8] c"\22'_\1C`\0BOc\10\1C&IP97d\1B\0E,\03A$)O6\\\02\12\11\1E8\12$2.b\1B\18>+\13\00Sc\17%b23)\14R+=\1Aa\12\1D\0E\02\19$\14=5B\18P8WZ)WH'\09\08\03\1A\19,.I6Id2:_\1F<\13CP/V\0BG !", [100 x i8] c"\17\15K\09]PVCS\0B:^\17\1E/``?\138^O*\1B\18Y\0C\01\19,#1AL:\17\15\09Z\04W\0D@\09\0AMHH'[\1C!FF<<\18H>1S?@/\04Y%\19b\1A`U\06\19^\10\01\1F6)\160J:\11d\11\07G-9\13J\14CNK\03FI", [100 x i8] c"`A9D9\102:\0E\04c$4&<$%++KYB^>5<\06\1B\1DLd\\\06\16;?\05\09\15\13\0DV\15\1F\18/C=Z\0A#,*\1DI_7O\1636X*\1A\0A\008R\09MCY\1CX\144\225PZ\1D\0E\22H\09\06BAU6R\04*\17a\12\174dd", [100 x i8] c"_B6\17\13(K\13<\14\08Y#*<\0A0])c.\16E6-B&#\11%\00\0CE6#6=LI\14a0\08bZ#\07\04^\0FE\05%&<S\03bT\14\01Tc$\03d9@L`2&+\19#d<\08F5\17&:\1B*TL\0B0;c\0F\08a3\0Ba\07*&", [100 x i8] c"F:L\0CSM\0B*3/=KVVD^E+\05\10\01\03\1F\09d1W>\16_d\\5)G#\110,E`\04\09/8M(\19V-\07W0\05>\0E\140L\08+LC>\10%a\00U\06#PN\0A\1A!5!\18&N \18]\034\06Zd0b\08Z@F\06C!I4", [100 x i8] c"'\07b\10T[\10$\17(JC&@;)\0F\1FaQP=8#\18\19)\\\18P\09\1E5\06\0C$a\1CHVE\0B5\06KN\0E8L\0A%7%]8>Tb\13K+\1C\04a\00S b\0BG1PR\014\17PB-7+0LP(\1F\07[_]\1F&\14\01\00XT 3_", [100 x i8] c"\02d(U\01;J/[\12D!C\09PI\065\1D\01.<\05 =\05V\0B\03$H\06$\0C9%Ga2=\0E\11=/]\06\14c\19\0FB%LG$\02*\15P\0C:4\12^\1E)aC\03\0C^\11`6\1FX\1A3V\12B47\07Y[MbO8\09$J^`\03\22\\F%", [100 x i8] c"\03@\14AT34MD%_\007\0F\07\0A\062\07UI\10W.\09R2\09'V\0C\081 Id2\18L\11\1BF\11S3\\]\17\07BJPR<\1A9)*BP\1BNXML\1A*\192\11\09N5\1A\1A\03TU\1B\\2\00G\1F\1B?X\22\04\13\0E aDKH_\10@\0A", [100 x i8] c"dIX4AP\151@\0E\06\0D\0FM\0A\08\06@*\0AS\16\08-[1T3A/\1B\1EVRR2=FA\\TGGA\0ERI\14\0B\0Fa=%\05H^67\0AVD&\0F5\13@FP!\22%\10H\08RV86\05!E\01^IIBB\1BWMO7\0E^Jd9+-Z", [100 x i8] c",SI\0F[6\00.JHO\09''R\0CG\0D\059ZT\0BFM4E\00_\0E8&?\1C\1350\13AY9\09ba\0E-\08U:P*\0E?\132\05GVHBB\1CF\1C8ZQGK\0B; W8\1C\01C\02V[R\1BG\0A/\15R\11\0661&RVB\03K\0CJ\0F", [100 x i8] c"\17c/\09\14K\0AW+?,[Z\0E\00\02#SW\07\02\01-TWM5\1BY^+N\\ZX\0C\1F@AJ]\08A1\17\1F3\18P\03cR\05\09\1F\\WU\13)N>\13#\11I\0D0\02OY`5\13,*2=C\1EA\1FN$(\09^]<\0C\22\03(5&\18\\4H^", [100 x i8] c"a<Y\0FOc:`\1A[\\[\15E]\1B,V\14\03A6\06GI\0B_@\1DC\17\\]O\06&M\1E!\02\14[;\07;3\01\03\03\15ID).\04P9d\09V  +\18\0A1\1CXP\1B8B\11R(M ).\01\1CU#E\1E(\0E5'\17\04G7/=Ba8\13*", [100 x i8] c"S)J\00\16PM\15\14Y\16\0EI:SFb?\16\02V\1B')(BI$\15\\,\04 U\04\15@/*U\01@A(X0\093Mc5?\\:\03\1F\18L\22\0B!,\0F\1F\1CV4]c^+d\18\07(\0B\15\0F?c\0DR=\04(\1E\02\1EH$)GP\17\01\08\08\14C\07"], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @dijkstra_init() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  store volatile i32 0, ptr %3, align 4
  store i32 0, ptr %1, align 4
  br label %4

4:                                                ; preds = %27, %0
  %5 = load i32, ptr %1, align 4
  %6 = icmp slt i32 %5, 100
  br i1 %6, label %7, label %30

7:                                                ; preds = %4
  store i32 0, ptr %2, align 4
  br label %8

8:                                                ; preds = %23, %7
  %9 = load i32, ptr %2, align 4
  %10 = icmp slt i32 %9, 100
  br i1 %10, label %11, label %26

11:                                               ; preds = %8
  %12 = load volatile i32, ptr %3, align 4
  %13 = load i32, ptr %1, align 4
  %14 = sext i32 %13 to i64
  %15 = getelementptr inbounds [100 x [100 x i8]], ptr @dijkstra_AdjMatrix, i64 0, i64 %14
  %16 = load i32, ptr %2, align 4
  %17 = sext i32 %16 to i64
  %18 = getelementptr inbounds [100 x i8], ptr %15, i64 0, i64 %17
  %19 = load i8, ptr %18, align 1
  %20 = zext i8 %19 to i32
  %21 = xor i32 %20, %12
  %22 = trunc i32 %21 to i8
  store i8 %22, ptr %18, align 1
  br label %23

23:                                               ; preds = %11
  %24 = load i32, ptr %2, align 4
  %25 = add nsw i32 %24, 1
  store i32 %25, ptr %2, align 4
  br label %8, !llvm.loop !6

26:                                               ; preds = %8
  br label %27

27:                                               ; preds = %26
  %28 = load i32, ptr %1, align 4
  %29 = add nsw i32 %28, 1
  store i32 %29, ptr %1, align 4
  br label %4, !llvm.loop !8

30:                                               ; preds = %4
  store i32 0, ptr @dijkstra_queueCount, align 4
  store i32 0, ptr @dijkstra_queueNext, align 4
  store ptr null, ptr @dijkstra_queueHead, align 8
  store i32 0, ptr @dijkstra_checksum, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @dijkstra_return() #0 {
  %1 = load i32, ptr @dijkstra_checksum, align 4
  %2 = icmp eq i32 %1, 25
  %3 = zext i1 %2 to i64
  %4 = select i1 %2, i32 0, i32 -1
  ret i32 %4
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @dijkstra_enqueue(i32 noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store i32 %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  %10 = load i32, ptr @dijkstra_queueNext, align 4
  %11 = sext i32 %10 to i64
  %12 = getelementptr inbounds [1000 x %struct._QITEM], ptr @dijkstra_queueItems, i64 0, i64 %11
  store ptr %12, ptr %8, align 8
  %13 = load ptr, ptr @dijkstra_queueHead, align 8
  store ptr %13, ptr %9, align 8
  %14 = load i32, ptr @dijkstra_queueNext, align 4
  %15 = add nsw i32 %14, 1
  store i32 %15, ptr @dijkstra_queueNext, align 4
  %16 = icmp sge i32 %15, 1000
  br i1 %16, label %17, label %18

17:                                               ; preds = %3
  store i32 -1, ptr %4, align 4
  br label %51

18:                                               ; preds = %3
  %19 = load i32, ptr %5, align 4
  %20 = load ptr, ptr %8, align 8
  %21 = getelementptr inbounds %struct._QITEM, ptr %20, i32 0, i32 0
  store i32 %19, ptr %21, align 8
  %22 = load i32, ptr %6, align 4
  %23 = load ptr, ptr %8, align 8
  %24 = getelementptr inbounds %struct._QITEM, ptr %23, i32 0, i32 1
  store i32 %22, ptr %24, align 4
  %25 = load i32, ptr %7, align 4
  %26 = load ptr, ptr %8, align 8
  %27 = getelementptr inbounds %struct._QITEM, ptr %26, i32 0, i32 2
  store i32 %25, ptr %27, align 8
  %28 = load ptr, ptr %8, align 8
  %29 = getelementptr inbounds %struct._QITEM, ptr %28, i32 0, i32 3
  store ptr null, ptr %29, align 8
  %30 = load ptr, ptr %9, align 8
  %31 = icmp ne ptr %30, null
  br i1 %31, label %34, label %32

32:                                               ; preds = %18
  %33 = load ptr, ptr %8, align 8
  store ptr %33, ptr @dijkstra_queueHead, align 8
  br label %48

34:                                               ; preds = %18
  br label %35

35:                                               ; preds = %40, %34
  %36 = load ptr, ptr %9, align 8
  %37 = getelementptr inbounds %struct._QITEM, ptr %36, i32 0, i32 3
  %38 = load ptr, ptr %37, align 8
  %39 = icmp ne ptr %38, null
  br i1 %39, label %40, label %44

40:                                               ; preds = %35
  %41 = load ptr, ptr %9, align 8
  %42 = getelementptr inbounds %struct._QITEM, ptr %41, i32 0, i32 3
  %43 = load ptr, ptr %42, align 8
  store ptr %43, ptr %9, align 8
  br label %35, !llvm.loop !9

44:                                               ; preds = %35
  %45 = load ptr, ptr %8, align 8
  %46 = load ptr, ptr %9, align 8
  %47 = getelementptr inbounds %struct._QITEM, ptr %46, i32 0, i32 3
  store ptr %45, ptr %47, align 8
  br label %48

48:                                               ; preds = %44, %32
  %49 = load i32, ptr @dijkstra_queueCount, align 4
  %50 = add nsw i32 %49, 1
  store i32 %50, ptr @dijkstra_queueCount, align 4
  store i32 0, ptr %4, align 4
  br label %51

51:                                               ; preds = %48, %17
  %52 = load i32, ptr %4, align 4
  ret i32 %52
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @dijkstra_dequeue(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr @dijkstra_queueHead, align 8
  %8 = icmp ne ptr %7, null
  br i1 %8, label %9, label %27

9:                                                ; preds = %3
  %10 = load ptr, ptr @dijkstra_queueHead, align 8
  %11 = getelementptr inbounds %struct._QITEM, ptr %10, i32 0, i32 0
  %12 = load i32, ptr %11, align 8
  %13 = load ptr, ptr %4, align 8
  store i32 %12, ptr %13, align 4
  %14 = load ptr, ptr @dijkstra_queueHead, align 8
  %15 = getelementptr inbounds %struct._QITEM, ptr %14, i32 0, i32 1
  %16 = load i32, ptr %15, align 4
  %17 = load ptr, ptr %5, align 8
  store i32 %16, ptr %17, align 4
  %18 = load ptr, ptr @dijkstra_queueHead, align 8
  %19 = getelementptr inbounds %struct._QITEM, ptr %18, i32 0, i32 2
  %20 = load i32, ptr %19, align 8
  %21 = load ptr, ptr %6, align 8
  store i32 %20, ptr %21, align 4
  %22 = load ptr, ptr @dijkstra_queueHead, align 8
  %23 = getelementptr inbounds %struct._QITEM, ptr %22, i32 0, i32 3
  %24 = load ptr, ptr %23, align 8
  store ptr %24, ptr @dijkstra_queueHead, align 8
  %25 = load i32, ptr @dijkstra_queueCount, align 4
  %26 = add nsw i32 %25, -1
  store i32 %26, ptr @dijkstra_queueCount, align 4
  br label %27

27:                                               ; preds = %9, %3
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @dijkstra_qcount() #0 {
  %1 = load i32, ptr @dijkstra_queueCount, align 4
  ret i32 %1
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @dijkstra_find(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store i32 %1, ptr %5, align 4
  store i32 0, ptr %8, align 4
  store i32 0, ptr %10, align 4
  store i32 0, ptr %6, align 4
  br label %12

12:                                               ; preds = %24, %2
  %13 = load i32, ptr %6, align 4
  %14 = icmp slt i32 %13, 100
  br i1 %14, label %15, label %27

15:                                               ; preds = %12
  %16 = load i32, ptr %6, align 4
  %17 = sext i32 %16 to i64
  %18 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %17
  %19 = getelementptr inbounds %struct._NODE, ptr %18, i32 0, i32 0
  store i32 9999, ptr %19, align 8
  %20 = load i32, ptr %6, align 4
  %21 = sext i32 %20 to i64
  %22 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %21
  %23 = getelementptr inbounds %struct._NODE, ptr %22, i32 0, i32 1
  store i32 9999, ptr %23, align 4
  br label %24

24:                                               ; preds = %15
  %25 = load i32, ptr %6, align 4
  %26 = add nsw i32 %25, 1
  store i32 %26, ptr %6, align 4
  br label %12, !llvm.loop !10

27:                                               ; preds = %12
  %28 = load i32, ptr %4, align 4
  %29 = load i32, ptr %5, align 4
  %30 = icmp eq i32 %28, %29
  br i1 %30, label %31, label %32

31:                                               ; preds = %27
  br label %109

32:                                               ; preds = %27
  %33 = load i32, ptr %4, align 4
  %34 = sext i32 %33 to i64
  %35 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %34
  %36 = getelementptr inbounds %struct._NODE, ptr %35, i32 0, i32 0
  store i32 0, ptr %36, align 8
  %37 = load i32, ptr %4, align 4
  %38 = sext i32 %37 to i64
  %39 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %38
  %40 = getelementptr inbounds %struct._NODE, ptr %39, i32 0, i32 1
  store i32 9999, ptr %40, align 4
  %41 = load i32, ptr %4, align 4
  %42 = call i32 @dijkstra_enqueue(i32 noundef %41, i32 noundef 0, i32 noundef 9999)
  %43 = icmp eq i32 %42, -1
  br i1 %43, label %44, label %45

44:                                               ; preds = %32
  store i32 -1, ptr %3, align 4
  br label %110

45:                                               ; preds = %32
  br label %46

46:                                               ; preds = %107, %45
  %47 = call i32 @dijkstra_qcount()
  %48 = icmp sgt i32 %47, 0
  br i1 %48, label %49, label %108

49:                                               ; preds = %46
  call void @dijkstra_dequeue(ptr noundef %8, ptr noundef %10, ptr noundef %7)
  store i32 0, ptr %11, align 4
  br label %50

50:                                               ; preds = %104, %49
  %51 = load i32, ptr %11, align 4
  %52 = icmp slt i32 %51, 100
  br i1 %52, label %53, label %107

53:                                               ; preds = %50
  %54 = load i32, ptr %8, align 4
  %55 = sext i32 %54 to i64
  %56 = getelementptr inbounds [100 x [100 x i8]], ptr @dijkstra_AdjMatrix, i64 0, i64 %55
  %57 = load i32, ptr %11, align 4
  %58 = sext i32 %57 to i64
  %59 = getelementptr inbounds [100 x i8], ptr %56, i64 0, i64 %58
  %60 = load i8, ptr %59, align 1
  %61 = zext i8 %60 to i32
  store i32 %61, ptr %9, align 4
  %62 = icmp ne i32 %61, 9999
  br i1 %62, label %63, label %103

63:                                               ; preds = %53
  %64 = load i32, ptr %11, align 4
  %65 = sext i32 %64 to i64
  %66 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %65
  %67 = getelementptr inbounds %struct._NODE, ptr %66, i32 0, i32 0
  %68 = load i32, ptr %67, align 8
  %69 = icmp eq i32 9999, %68
  br i1 %69, label %80, label %70

70:                                               ; preds = %63
  %71 = load i32, ptr %11, align 4
  %72 = sext i32 %71 to i64
  %73 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %72
  %74 = getelementptr inbounds %struct._NODE, ptr %73, i32 0, i32 0
  %75 = load i32, ptr %74, align 8
  %76 = load i32, ptr %9, align 4
  %77 = load i32, ptr %10, align 4
  %78 = add nsw i32 %76, %77
  %79 = icmp sgt i32 %75, %78
  br i1 %79, label %80, label %102

80:                                               ; preds = %70, %63
  %81 = load i32, ptr %10, align 4
  %82 = load i32, ptr %9, align 4
  %83 = add nsw i32 %81, %82
  %84 = load i32, ptr %11, align 4
  %85 = sext i32 %84 to i64
  %86 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %85
  %87 = getelementptr inbounds %struct._NODE, ptr %86, i32 0, i32 0
  store i32 %83, ptr %87, align 8
  %88 = load i32, ptr %8, align 4
  %89 = load i32, ptr %11, align 4
  %90 = sext i32 %89 to i64
  %91 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %90
  %92 = getelementptr inbounds %struct._NODE, ptr %91, i32 0, i32 1
  store i32 %88, ptr %92, align 4
  %93 = load i32, ptr %11, align 4
  %94 = load i32, ptr %10, align 4
  %95 = load i32, ptr %9, align 4
  %96 = add nsw i32 %94, %95
  %97 = load i32, ptr %8, align 4
  %98 = call i32 @dijkstra_enqueue(i32 noundef %93, i32 noundef %96, i32 noundef %97)
  %99 = icmp eq i32 %98, -1
  br i1 %99, label %100, label %101

100:                                              ; preds = %80
  store i32 -1, ptr %3, align 4
  br label %110

101:                                              ; preds = %80
  br label %102

102:                                              ; preds = %101, %70
  br label %103

103:                                              ; preds = %102, %53
  br label %104

104:                                              ; preds = %103
  %105 = load i32, ptr %11, align 4
  %106 = add nsw i32 %105, 1
  store i32 %106, ptr %11, align 4
  br label %50, !llvm.loop !11

107:                                              ; preds = %50
  br label %46, !llvm.loop !12

108:                                              ; preds = %46
  br label %109

109:                                              ; preds = %108, %31
  store i32 0, ptr %3, align 4
  br label %110

110:                                              ; preds = %109, %100, %44
  %111 = load i32, ptr %3, align 4
  ret i32 %111
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @dijkstra_main() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  store i32 50, ptr %2, align 4
  br label %3

3:                                                ; preds = %25, %0
  %4 = load i32, ptr %1, align 4
  %5 = icmp slt i32 %4, 20
  br i1 %5, label %6, label %30

6:                                                ; preds = %3
  %7 = load i32, ptr %2, align 4
  %8 = srem i32 %7, 100
  store i32 %8, ptr %2, align 4
  %9 = load i32, ptr %1, align 4
  %10 = load i32, ptr %2, align 4
  %11 = call i32 @dijkstra_find(i32 noundef %9, i32 noundef %10)
  %12 = icmp eq i32 %11, -1
  br i1 %12, label %13, label %16

13:                                               ; preds = %6
  %14 = load i32, ptr @dijkstra_checksum, align 4
  %15 = add nsw i32 %14, -1
  store i32 %15, ptr @dijkstra_checksum, align 4
  br label %30

16:                                               ; preds = %6
  %17 = load i32, ptr %2, align 4
  %18 = sext i32 %17 to i64
  %19 = getelementptr inbounds [100 x %struct._NODE], ptr @dijkstra_rgnNodes, i64 0, i64 %18
  %20 = getelementptr inbounds %struct._NODE, ptr %19, i32 0, i32 0
  %21 = load i32, ptr %20, align 8
  %22 = load i32, ptr @dijkstra_checksum, align 4
  %23 = add nsw i32 %22, %21
  store i32 %23, ptr @dijkstra_checksum, align 4
  br label %24

24:                                               ; preds = %16
  store i32 0, ptr @dijkstra_queueNext, align 4
  br label %25

25:                                               ; preds = %24
  %26 = load i32, ptr %1, align 4
  %27 = add nsw i32 %26, 1
  store i32 %27, ptr %1, align 4
  %28 = load i32, ptr %2, align 4
  %29 = add nsw i32 %28, 1
  store i32 %29, ptr %2, align 4
  br label %3, !llvm.loop !13

30:                                               ; preds = %13, %3
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @dijkstra_init()
  call void @dijkstra_main()
  %2 = call i32 @dijkstra_return()
  ret i32 %2
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

!llvm.ident = !{!0, !0}
!llvm.module.flags = !{!1, !2, !3, !4, !5}

!0 = !{!"clang version 16.0.6 (https://github.com/llvm/llvm-project.git 7cbf1a2591520c2491aa35339f227775f4d3adf6)"}
!1 = !{i32 1, !"wchar_size", i32 4}
!2 = !{i32 8, !"PIC Level", i32 2}
!3 = !{i32 7, !"PIE Level", i32 2}
!4 = !{i32 7, !"uwtable", i32 2}
!5 = !{i32 7, !"frame-pointer", i32 2}
!6 = distinct !{!6, !7}
!7 = !{!"llvm.loop.mustprogress"}
!8 = distinct !{!8, !7}
!9 = distinct !{!9, !7}
!10 = distinct !{!10, !7}
!11 = distinct !{!11, !7}
!12 = distinct !{!12, !7}
!13 = distinct !{!13, !7}
