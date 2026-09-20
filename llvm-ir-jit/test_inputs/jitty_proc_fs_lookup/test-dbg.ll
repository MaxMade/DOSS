; ModuleID = 'jitty_proc_fs_lookup/test.c'
source_filename = "jitty_proc_fs_lookup/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.fs_proc_dir_entry = type { ptr, i32 }
%struct.fs_proc_dir_entries = type { i64, ptr }

@.str = private unnamed_addr constant [11 x i8] c"interrupts\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [8 x i8] c"cmdline\00", align 1, !dbg !7
@__const.main.children = private unnamed_addr constant [2 x %struct.fs_proc_dir_entry] [%struct.fs_proc_dir_entry { ptr @.str, i32 12 }, %struct.fs_proc_dir_entry { ptr @.str.1, i32 11 }], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !89 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [2 x %struct.fs_proc_dir_entry], align 16
  %7 = alloca %struct.fs_proc_dir_entries, align 8
  %8 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !96, metadata !DIExpression()), !dbg !97
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !98, metadata !DIExpression()), !dbg !99
  call void @llvm.dbg.declare(metadata ptr %6, metadata !100, metadata !DIExpression()), !dbg !110
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.main.children, i64 32, i1 false), !dbg !110
  call void @llvm.dbg.declare(metadata ptr %7, metadata !111, metadata !DIExpression()), !dbg !122
  %9 = getelementptr inbounds %struct.fs_proc_dir_entries, ptr %7, i32 0, i32 0, !dbg !123
  store i64 2, ptr %9, align 8, !dbg !123
  %10 = getelementptr inbounds %struct.fs_proc_dir_entries, ptr %7, i32 0, i32 1, !dbg !123
  %11 = getelementptr inbounds [2 x %struct.fs_proc_dir_entry], ptr %6, i64 0, i64 0, !dbg !124
  store ptr %11, ptr %10, align 8, !dbg !123
  call void @llvm.dbg.declare(metadata ptr %8, metadata !125, metadata !DIExpression()), !dbg !126
  %12 = call i32 @fs_proc_lookup_child(ptr noundef %7, ptr noundef @.str.1), !dbg !127
  store i32 %12, ptr %8, align 4, !dbg !126
  %13 = load i32, ptr %8, align 4, !dbg !128
  %14 = icmp eq i32 %13, 11, !dbg !130
  br i1 %14, label %15, label %16, !dbg !131

15:                                               ; preds = %2
  store i32 0, ptr %3, align 4, !dbg !132
  br label %17, !dbg !132

16:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !134
  br label %17, !dbg !134

17:                                               ; preds = %16, %15
  %18 = load i32, ptr %3, align 4, !dbg !135
  ret i32 %18, !dbg !135
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @fs_proc_lookup_child(ptr noundef %0, ptr noundef %1) #0 !dbg !136 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !141, metadata !DIExpression()), !dbg !142
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !143, metadata !DIExpression()), !dbg !144
  call void @llvm.dbg.declare(metadata ptr %6, metadata !145, metadata !DIExpression()), !dbg !147
  store i64 0, ptr %6, align 8, !dbg !147
  br label %7, !dbg !148

7:                                                ; preds = %33, %2
  %8 = load i64, ptr %6, align 8, !dbg !149
  %9 = load ptr, ptr %4, align 8, !dbg !151
  %10 = getelementptr inbounds %struct.fs_proc_dir_entries, ptr %9, i32 0, i32 0, !dbg !152
  %11 = load i64, ptr %10, align 8, !dbg !152
  %12 = icmp ult i64 %8, %11, !dbg !153
  br i1 %12, label %13, label %36, !dbg !154

13:                                               ; preds = %7
  %14 = load ptr, ptr %4, align 8, !dbg !155
  %15 = getelementptr inbounds %struct.fs_proc_dir_entries, ptr %14, i32 0, i32 1, !dbg !158
  %16 = load ptr, ptr %15, align 8, !dbg !158
  %17 = load i64, ptr %6, align 8, !dbg !159
  %18 = getelementptr inbounds %struct.fs_proc_dir_entry, ptr %16, i64 %17, !dbg !155
  %19 = getelementptr inbounds %struct.fs_proc_dir_entry, ptr %18, i32 0, i32 0, !dbg !160
  %20 = load ptr, ptr %19, align 8, !dbg !160
  %21 = load ptr, ptr %5, align 8, !dbg !161
  %22 = call i32 @strcmp(ptr noundef %20, ptr noundef %21) #4, !dbg !162
  %23 = icmp ne i32 %22, 0, !dbg !162
  br i1 %23, label %32, label %24, !dbg !163

24:                                               ; preds = %13
  %25 = load ptr, ptr %4, align 8, !dbg !164
  %26 = getelementptr inbounds %struct.fs_proc_dir_entries, ptr %25, i32 0, i32 1, !dbg !166
  %27 = load ptr, ptr %26, align 8, !dbg !166
  %28 = load i64, ptr %6, align 8, !dbg !167
  %29 = getelementptr inbounds %struct.fs_proc_dir_entry, ptr %27, i64 %28, !dbg !164
  %30 = getelementptr inbounds %struct.fs_proc_dir_entry, ptr %29, i32 0, i32 1, !dbg !168
  %31 = load i32, ptr %30, align 8, !dbg !168
  store i32 %31, ptr %3, align 4, !dbg !169
  br label %37, !dbg !169

32:                                               ; preds = %13
  br label %33, !dbg !170

33:                                               ; preds = %32
  %34 = load i64, ptr %6, align 8, !dbg !171
  %35 = add i64 %34, 1, !dbg !171
  store i64 %35, ptr %6, align 8, !dbg !171
  br label %7, !dbg !172, !llvm.loop !173

36:                                               ; preds = %7
  store i32 0, ptr %3, align 4, !dbg !176
  br label %37, !dbg !176

37:                                               ; preds = %36, %24
  %38 = load i32, ptr %3, align 4, !dbg !177
  ret i32 %38, !dbg !177
}

; Function Attrs: nounwind willreturn memory(read)
declare i32 @strcmp(ptr noundef, ptr noundef) #3

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nounwind willreturn memory(read) "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind willreturn memory(read) }

!llvm.dbg.cu = !{!12}
!llvm.module.flags = !{!81, !82, !83, !84, !85, !86, !87}
!llvm.ident = !{!88}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 92, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "jitty_proc_fs_lookup/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "9301c61b6bf5067bcdb8e3b0719e51a8")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 88, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 11)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 93, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 64, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 8)
!12 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, enums: !13, globals: !80, splitDebugInlining: false, nameTableKind: None)
!13 = !{!14}
!14 = !DICompositeType(tag: DW_TAG_enumeration_type, name: "fs_proc_fn", file: !2, line: 3, baseType: !15, size: 32, elements: !16)
!15 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!16 = !{!17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40, !41, !42, !43, !44, !45, !46, !47, !48, !49, !50, !51, !52, !53, !54, !55, !56, !57, !58, !59, !60, !61, !62, !63, !64, !65, !66, !67, !68, !69, !70, !71, !72, !73, !74, !75, !76, !77, !78, !79}
!17 = !DIEnumerator(name: "FS_PROC_INVALID", value: 0)
!18 = !DIEnumerator(name: "FS_PROC", value: 10)
!19 = !DIEnumerator(name: "FS_PROC_CMDLINE", value: 11)
!20 = !DIEnumerator(name: "FS_PROC_INTERRUPTS", value: 12)
!21 = !DIEnumerator(name: "FS_PROC_LOADAVG", value: 13)
!22 = !DIEnumerator(name: "FS_PROC_MEMINFO", value: 14)
!23 = !DIEnumerator(name: "FS_PROC_NET", value: 15)
!24 = !DIEnumerator(name: "FS_PROC_SELF", value: 16)
!25 = !DIEnumerator(name: "FS_PROC_STAT", value: 17)
!26 = !DIEnumerator(name: "FS_PROC_THREAD_SELF", value: 18)
!27 = !DIEnumerator(name: "FS_PROC_UPTIME", value: 19)
!28 = !DIEnumerator(name: "FS_PROC_TGID", value: 20)
!29 = !DIEnumerator(name: "FS_PROC_TGID_CMDLINE", value: 21)
!30 = !DIEnumerator(name: "FS_PROC_TGID_CWD", value: 22)
!31 = !DIEnumerator(name: "FS_PROC_TGID_COMM", value: 23)
!32 = !DIEnumerator(name: "FS_PROC_TGID_FD", value: 24)
!33 = !DIEnumerator(name: "FS_PROC_TGID_ENVIRON", value: 25)
!34 = !DIEnumerator(name: "FS_PROC_TGID_EXE", value: 26)
!35 = !DIEnumerator(name: "FS_PROC_TGID_NET", value: 27)
!36 = !DIEnumerator(name: "FS_PROC_TGID_OOM_ADJ", value: 28)
!37 = !DIEnumerator(name: "FS_PROC_TGID_OOM_SCORE_ADJ", value: 29)
!38 = !DIEnumerator(name: "FS_PROC_TGID_ROOT", value: 30)
!39 = !DIEnumerator(name: "FS_PROC_TGID_STAT", value: 31)
!40 = !DIEnumerator(name: "FS_PROC_TGID_STATM", value: 32)
!41 = !DIEnumerator(name: "FS_PROC_TGID_STATUS", value: 33)
!42 = !DIEnumerator(name: "FS_PROC_TGID_TASK", value: 34)
!43 = !DIEnumerator(name: "FS_PROC_TGID_UID_MAP", value: 35)
!44 = !DIEnumerator(name: "FS_PROC_TGID_GID_MAP", value: 36)
!45 = !DIEnumerator(name: "FS_PROC_TGID_SETGROUPS", value: 37)
!46 = !DIEnumerator(name: "FS_PROC_TGID_NS", value: 38)
!47 = !DIEnumerator(name: "FS_PROC_TGID_FD_FD", value: 39)
!48 = !DIEnumerator(name: "FS_PROC_TGID_NET_ARP", value: 40)
!49 = !DIEnumerator(name: "FS_PROC_TGID_NET_DEV", value: 41)
!50 = !DIEnumerator(name: "FS_PROC_TGID_NET_ROUTE", value: 42)
!51 = !DIEnumerator(name: "FS_PROC_TGID_NET_RPC", value: 43)
!52 = !DIEnumerator(name: "FS_PROC_TGID_NET_IF_INET6", value: 44)
!53 = !DIEnumerator(name: "FS_PROC_TGID_NET_RPC_AUTHUNIXIP", value: 45)
!54 = !DIEnumerator(name: "FS_PROC_TGID_NET_RPC_NFSDEXPORT", value: 46)
!55 = !DIEnumerator(name: "FS_PROC_TGID_NET_RPC_AUTHUNIXIP_CHANNEL", value: 47)
!56 = !DIEnumerator(name: "FS_PROC_TGID_NET_RPC_NFSDEXPORT_CHANNEL", value: 48)
!57 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID", value: 49)
!58 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_CMDLINE", value: 50)
!59 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_CWD", value: 51)
!60 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_COMM", value: 52)
!61 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_FD", value: 53)
!62 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_ENVIRON", value: 54)
!63 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_EXE", value: 55)
!64 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_NET", value: 56)
!65 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_OOM_ADJ", value: 57)
!66 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_OOM_SCORE_ADJ", value: 58)
!67 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_ROOT", value: 59)
!68 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_STAT", value: 60)
!69 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_STATM", value: 61)
!70 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_STATUS", value: 62)
!71 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_UID_MAP", value: 63)
!72 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_GID_MAP", value: 64)
!73 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_SETGROUPS", value: 65)
!74 = !DIEnumerator(name: "FS_PROC_TGID_TASK_TID_FD_FD", value: 66)
!75 = !DIEnumerator(name: "FS_PROC_TGID_NS_USER", value: 67)
!76 = !DIEnumerator(name: "FS_PROC_TGID_NS_PID", value: 68)
!77 = !DIEnumerator(name: "FS_PROC_TGID_NS_NET", value: 69)
!78 = !DIEnumerator(name: "FS_PROC_TGID_NS_MOUNT", value: 70)
!79 = !DIEnumerator(name: "FS_PROC_MAX_FN", value: 71)
!80 = !{!0, !7}
!81 = !{i32 7, !"Dwarf Version", i32 5}
!82 = !{i32 2, !"Debug Info Version", i32 3}
!83 = !{i32 1, !"wchar_size", i32 4}
!84 = !{i32 8, !"PIC Level", i32 2}
!85 = !{i32 7, !"PIE Level", i32 2}
!86 = !{i32 7, !"uwtable", i32 2}
!87 = !{i32 7, !"frame-pointer", i32 2}
!88 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!89 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 89, type: !90, scopeLine: 89, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !12, retainedNodes: !95)
!90 = !DISubroutineType(types: !91)
!91 = !{!92, !92, !93}
!92 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!93 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !94, size: 64)
!94 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!95 = !{}
!96 = !DILocalVariable(name: "argc", arg: 1, scope: !89, file: !2, line: 89, type: !92)
!97 = !DILocation(line: 89, column: 14, scope: !89)
!98 = !DILocalVariable(name: "argv", arg: 2, scope: !89, file: !2, line: 89, type: !93)
!99 = !DILocation(line: 89, column: 26, scope: !89)
!100 = !DILocalVariable(name: "children", scope: !89, file: !2, line: 91, type: !101)
!101 = !DICompositeType(tag: DW_TAG_array_type, baseType: !102, size: 256, elements: !108)
!102 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "fs_proc_dir_entry", file: !2, line: 69, size: 128, elements: !103)
!103 = !{!104, !107}
!104 = !DIDerivedType(tag: DW_TAG_member, name: "name", scope: !102, file: !2, line: 70, baseType: !105, size: 64)
!105 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !106, size: 64)
!106 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!107 = !DIDerivedType(tag: DW_TAG_member, name: "fn", scope: !102, file: !2, line: 71, baseType: !14, size: 32, offset: 64)
!108 = !{!109}
!109 = !DISubrange(count: 2)
!110 = !DILocation(line: 91, column: 27, scope: !89)
!111 = !DILocalVariable(name: "proc", scope: !89, file: !2, line: 96, type: !112)
!112 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "fs_proc_dir_entries", file: !2, line: 74, size: 128, elements: !113)
!113 = !{!114, !119}
!114 = !DIDerivedType(tag: DW_TAG_member, name: "num_children", scope: !112, file: !2, line: 75, baseType: !115, size: 64)
!115 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !116)
!116 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !117, line: 18, baseType: !118)
!117 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!118 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!119 = !DIDerivedType(tag: DW_TAG_member, name: "children", scope: !112, file: !2, line: 76, baseType: !120, size: 64, offset: 64)
!120 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !121, size: 64)
!121 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !102)
!122 = !DILocation(line: 96, column: 29, scope: !89)
!123 = !DILocation(line: 96, column: 36, scope: !89)
!124 = !DILocation(line: 98, column: 16, scope: !89)
!125 = !DILocalVariable(name: "fn", scope: !89, file: !2, line: 101, type: !14)
!126 = !DILocation(line: 101, column: 18, scope: !89)
!127 = !DILocation(line: 101, column: 23, scope: !89)
!128 = !DILocation(line: 102, column: 6, scope: !129)
!129 = distinct !DILexicalBlock(scope: !89, file: !2, line: 102, column: 6)
!130 = !DILocation(line: 102, column: 9, scope: !129)
!131 = !DILocation(line: 102, column: 6, scope: !89)
!132 = !DILocation(line: 103, column: 3, scope: !133)
!133 = distinct !DILexicalBlock(scope: !129, file: !2, line: 102, column: 29)
!134 = !DILocation(line: 105, column: 2, scope: !89)
!135 = !DILocation(line: 106, column: 1, scope: !89)
!136 = distinct !DISubprogram(name: "fs_proc_lookup_child", scope: !2, file: !2, line: 80, type: !137, scopeLine: 80, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !12, retainedNodes: !95)
!137 = !DISubroutineType(types: !138)
!138 = !{!14, !139, !105}
!139 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !140, size: 64)
!140 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !112)
!141 = !DILocalVariable(name: "dir", arg: 1, scope: !136, file: !2, line: 80, type: !139)
!142 = !DILocation(line: 80, column: 56, scope: !136)
!143 = !DILocalVariable(name: "name", arg: 2, scope: !136, file: !2, line: 80, type: !105)
!144 = !DILocation(line: 80, column: 73, scope: !136)
!145 = !DILocalVariable(name: "i", scope: !146, file: !2, line: 81, type: !116)
!146 = distinct !DILexicalBlock(scope: !136, file: !2, line: 81, column: 3)
!147 = !DILocation(line: 81, column: 15, scope: !146)
!148 = !DILocation(line: 81, column: 8, scope: !146)
!149 = !DILocation(line: 81, column: 22, scope: !150)
!150 = distinct !DILexicalBlock(scope: !146, file: !2, line: 81, column: 3)
!151 = !DILocation(line: 81, column: 26, scope: !150)
!152 = !DILocation(line: 81, column: 31, scope: !150)
!153 = !DILocation(line: 81, column: 24, scope: !150)
!154 = !DILocation(line: 81, column: 3, scope: !146)
!155 = !DILocation(line: 82, column: 17, scope: !156)
!156 = distinct !DILexicalBlock(scope: !157, file: !2, line: 82, column: 9)
!157 = distinct !DILexicalBlock(scope: !150, file: !2, line: 81, column: 50)
!158 = !DILocation(line: 82, column: 22, scope: !156)
!159 = !DILocation(line: 82, column: 31, scope: !156)
!160 = !DILocation(line: 82, column: 34, scope: !156)
!161 = !DILocation(line: 82, column: 40, scope: !156)
!162 = !DILocation(line: 82, column: 10, scope: !156)
!163 = !DILocation(line: 82, column: 9, scope: !157)
!164 = !DILocation(line: 83, column: 14, scope: !165)
!165 = distinct !DILexicalBlock(scope: !156, file: !2, line: 82, column: 47)
!166 = !DILocation(line: 83, column: 19, scope: !165)
!167 = !DILocation(line: 83, column: 28, scope: !165)
!168 = !DILocation(line: 83, column: 31, scope: !165)
!169 = !DILocation(line: 83, column: 7, scope: !165)
!170 = !DILocation(line: 85, column: 3, scope: !157)
!171 = !DILocation(line: 81, column: 45, scope: !150)
!172 = !DILocation(line: 81, column: 3, scope: !150)
!173 = distinct !{!173, !154, !174, !175}
!174 = !DILocation(line: 85, column: 3, scope: !146)
!175 = !{!"llvm.loop.mustprogress"}
!176 = !DILocation(line: 86, column: 3, scope: !136)
!177 = !DILocation(line: 87, column: 1, scope: !136)
