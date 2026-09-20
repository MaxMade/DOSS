; ModuleID = 'intrinsic_memset/test.c'
source_filename = "intrinsic_memset/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.arr = private unnamed_addr constant [10 x i8] c"\01\02\03\04\05\06\07\08\09\0A", align 1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [10 x i8], align 1
  %7 = alloca i64, align 8
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !27
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %6, ptr align 1 @__const.main.arr, i64 10, i1 false), !dbg !27
  call void @llvm.dbg.declare(metadata ptr %7, metadata !28, metadata !DIExpression()), !dbg !33
  store i64 10, ptr %7, align 8, !dbg !33
  %10 = getelementptr inbounds [10 x i8], ptr %6, i64 0, i64 0, !dbg !34
  call void @llvm.memset.p0.i64(ptr align 1 %10, i8 1, i64 10, i1 false), !dbg !34
  call void @llvm.dbg.declare(metadata ptr %8, metadata !35, metadata !DIExpression()), !dbg !36
  store i32 0, ptr %8, align 4, !dbg !36
  call void @llvm.dbg.declare(metadata ptr %9, metadata !37, metadata !DIExpression()), !dbg !39
  store i32 0, ptr %9, align 4, !dbg !39
  br label %11, !dbg !40

11:                                               ; preds = %23, %2
  %12 = load i32, ptr %9, align 4, !dbg !41
  %13 = sext i32 %12 to i64, !dbg !41
  %14 = icmp ult i64 %13, 10, !dbg !43
  br i1 %14, label %15, label %26, !dbg !44

15:                                               ; preds = %11
  %16 = load i32, ptr %9, align 4, !dbg !45
  %17 = sext i32 %16 to i64, !dbg !47
  %18 = getelementptr inbounds [10 x i8], ptr %6, i64 0, i64 %17, !dbg !47
  %19 = load i8, ptr %18, align 1, !dbg !47
  %20 = zext i8 %19 to i32, !dbg !47
  %21 = load i32, ptr %8, align 4, !dbg !48
  %22 = add nsw i32 %21, %20, !dbg !48
  store i32 %22, ptr %8, align 4, !dbg !48
  br label %23, !dbg !49

23:                                               ; preds = %15
  %24 = load i32, ptr %9, align 4, !dbg !50
  %25 = add nsw i32 %24, 1, !dbg !50
  store i32 %25, ptr %9, align 4, !dbg !50
  br label %11, !dbg !51, !llvm.loop !52

26:                                               ; preds = %11
  %27 = load i32, ptr %8, align 4, !dbg !55
  ret i32 %27, !dbg !56
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #3

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nocallback nofree nounwind willreturn memory(argmem: write) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "intrinsic_memset/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "8089b9b057bf265f7b39259af4d7b7ec")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 3, type: !11, scopeLine: 4, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 3, type: !13)
!19 = !DILocation(line: 3, column: 15, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 3, type: !14)
!21 = !DILocation(line: 3, column: 27, scope: !10)
!22 = !DILocalVariable(name: "arr", scope: !10, file: !1, line: 5, type: !23)
!23 = !DICompositeType(tag: DW_TAG_array_type, baseType: !24, size: 80, elements: !25)
!24 = !DIBasicType(name: "unsigned char", size: 8, encoding: DW_ATE_unsigned_char)
!25 = !{!26}
!26 = !DISubrange(count: 10)
!27 = !DILocation(line: 5, column: 16, scope: !10)
!28 = !DILocalVariable(name: "LENGTH", scope: !10, file: !1, line: 7, type: !29)
!29 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !30)
!30 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !31, line: 18, baseType: !32)
!31 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!32 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!33 = !DILocation(line: 7, column: 15, scope: !10)
!34 = !DILocation(line: 8, column: 2, scope: !10)
!35 = !DILocalVariable(name: "sum", scope: !10, file: !1, line: 10, type: !13)
!36 = !DILocation(line: 10, column: 6, scope: !10)
!37 = !DILocalVariable(name: "i", scope: !38, file: !1, line: 11, type: !13)
!38 = distinct !DILexicalBlock(scope: !10, file: !1, line: 11, column: 2)
!39 = !DILocation(line: 11, column: 11, scope: !38)
!40 = !DILocation(line: 11, column: 7, scope: !38)
!41 = !DILocation(line: 11, column: 18, scope: !42)
!42 = distinct !DILexicalBlock(scope: !38, file: !1, line: 11, column: 2)
!43 = !DILocation(line: 11, column: 20, scope: !42)
!44 = !DILocation(line: 11, column: 2, scope: !38)
!45 = !DILocation(line: 12, column: 14, scope: !46)
!46 = distinct !DILexicalBlock(scope: !42, file: !1, line: 11, column: 35)
!47 = !DILocation(line: 12, column: 10, scope: !46)
!48 = !DILocation(line: 12, column: 7, scope: !46)
!49 = !DILocation(line: 13, column: 2, scope: !46)
!50 = !DILocation(line: 11, column: 31, scope: !42)
!51 = !DILocation(line: 11, column: 2, scope: !42)
!52 = distinct !{!52, !44, !53, !54}
!53 = !DILocation(line: 13, column: 2, scope: !38)
!54 = !{!"llvm.loop.mustprogress"}
!55 = !DILocation(line: 14, column: 9, scope: !10)
!56 = !DILocation(line: 14, column: 2, scope: !10)
