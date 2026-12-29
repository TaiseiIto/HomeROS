claudeはdockerコンテナ内で動かす．
環境を破壊してしまったとしてもコンテナを立て直すだけですむため，影響は軽微である．
なのでclaudeくんは環境を自由にいじってよい．
最初に念の為`systemd-detect-virt --container`でコンテナ内にいることを確認すること．
タスク完了時は必ず日本語で結論を述べてください．

# 調査項目

`cargo xtask install ~/VirtualBox/HomeROS/HomeROS.vhd`実行後，VirtualBoxの仮想マシンを起動してcom2のログを取った．
ログは`log/x64/virtualbox.com2.log`に保存した．
100295行目に`瑰污`という奇妙な文字列が現れている．
文字列の読み取り方を間違えている可能性があるので，調査してほしい．

# 調査結果

`瑰污`は文字列の読み取り方の誤りではなく，構造体の型の取り違えが原因である．

- `瑰污`はU+7470 U+6C61で，UTF-16LEのバイト列は`70 74 61 6C`，すなわちASCIIの`"ptal"`である．無関係なメモリを UTF-16 文字列として表示しただけである．
- 該当出力は`Info { action: AuthUntested, info_size: 0x0, name: "瑰污" }`で，`action`も`info_size`も0である．
- `standard/firmware/uefi/src/configuration.rs:65`は，`EFI_IMAGE_SECURITY_DATABASE_GUID`(`d719b2cb-3d3a-4596-a3bc-dad00e67656f`)の構成テーブルを`security::image_execution::Info`(`EFI_IMAGE_EXECUTION_INFO`)として直接キャストしている．
- UEFI仕様では，このGUIDの構成テーブルの実体は`EFI_IMAGE_EXECUTION_INFO_TABLE`である．先頭が`UINT32 NumberOfImages`で，その後ろに可変長の`EFI_IMAGE_EXECUTION_INFO`が`NumberOfImages`個並ぶ．
- そのため`action`に`NumberOfImages`(=0)が入り，`name`は存在しないエントリの位置を指してゴミ(`"ptal"`)を読んでいる．エントリは0件だったと考えられる．

## 修正方針

- `image_execution`に`Table { number_of_images: u32, ... }`を新設し，GUIDの対応先をそれに変更する．
- `Info`は`Table`の後ろに続く可変長エントリとして，`info_size`分ずつ進めながら`number_of_images`回だけ読む．
- `name`は`info_size`の範囲内で終端するまで読む．
